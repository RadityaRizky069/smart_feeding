import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/config/app_config.dart';
import '../../core/storage/session_store.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import '../auth/auth_controller.dart';
import '../dashboard/dashboard_provider.dart';
import '../history/logs_provider.dart';
import '../notifications/notifications_page.dart';
import '../schedules/schedules_page.dart';

/// Pengaturan — identitas sesi, server, dan keluar.
class SettingsPage extends ConsumerWidget {
  const SettingsPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final session = ref.watch(sessionStoreProvider);
    final user = session.user;
    final baseUrl = ref.watch(baseUrlProvider);

    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 96),
      children: [
        Text('Pengaturan', style: theme.textTheme.headlineSmall),
        const SizedBox(height: 16),

        // ── Sesi ──
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Akun', style: theme.textTheme.titleMedium),
                  const StatusBadge(label: 'LOGIN', tone: StatusTone.success),
                ],
              ),
              const SizedBox(height: 10),
              _Row(label: 'Nama pengguna', value: user?.username ?? '—'),
              const Divider(height: 18),
              _Row(label: 'Tampilan', value: user?.displayName ?? '—'),
              const Divider(height: 18),
              _Row(label: 'Peran', value: user?.role ?? '—'),
            ],
          ),
        ),
        const SizedBox(height: 12),

        // ── Server ──
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('Server', style: theme.textTheme.titleMedium),
              const SizedBox(height: 10),
              InkWell(
                borderRadius: BorderRadius.circular(12),
                onTap: () => _editBaseUrl(context, ref, baseUrl),
                child: Padding(
                  padding: const EdgeInsets.symmetric(vertical: 2),
                  child: Row(
                    mainAxisAlignment: MainAxisAlignment.spaceBetween,
                    children: [
                      Text('Base URL', style: theme.textTheme.bodyMedium),
                      Flexible(
                        child: Row(
                          mainAxisSize: MainAxisSize.min,
                          mainAxisAlignment: MainAxisAlignment.end,
                          children: [
                            Flexible(
                              child: Text(
                                baseUrl,
                                textAlign: TextAlign.end,
                                overflow: TextOverflow.ellipsis,
                                style: theme.textTheme.bodySmall,
                              ),
                            ),
                            const SizedBox(width: 6),
                            Icon(
                              Icons.edit_outlined,
                              size: 14,
                              color: theme.colorScheme.onSurfaceVariant,
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
              ),
              const Divider(height: 18),
              _Row(
                label: 'Mode default',
                value: baseUrl.contains('10.0.2.2')
                    ? 'Emulator Android'
                    : 'Perangkat fisik',
              ),
            ],
          ),
        ),
        const SizedBox(height: 12),

        // ── Info ──
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('AquaSense', style: theme.textTheme.titleMedium),
              const SizedBox(height: 6),
              Text(
                'Aplikasi Android untuk monitoring & kontrol smart aquarium. '
                'Berkomunikasi dengan backend via REST dan WebSocket.',
                style: theme.textTheme.bodySmall,
              ),
              const SizedBox(height: 10),
              const _Row(label: 'Fase', value: '3 — Jadwal & Notifikasi'),
            ],
          ),
        ),
        const SizedBox(height: 16),
        AppButton(
          label: 'Keluar',
          icon: Icons.logout,
          variant: AppButtonVariant.danger,
          expand: true,
          onPressed: () => ref.read(authControllerProvider).signOut(),
        ),
      ],
    );
  }

  /// Dialog ubah base URL — divalidasi dulu, lalu disimpan ke
  /// SharedPreferences, diterapkan ke [baseUrlProvider] (WS reconnect
  /// otomatis via realtimeProvider), dan data di-fetch ulang.
  Future<void> _editBaseUrl(
    BuildContext context,
    WidgetRef ref,
    String current,
  ) async {
    final controller = TextEditingController(text: current);
    String? error;

    final newUrl = await showDialog<String>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setState) {
          void submit() {
            final raw = controller.text.trim().replaceAll(RegExp(r'/+$'), '');
            final uri = Uri.tryParse(raw);
            if (uri == null ||
                !(uri.isScheme('http') || uri.isScheme('https')) ||
                uri.host.isEmpty) {
              setState(
                () => error = 'URL tidak valid — awali http:// atau https://',
              );
              return;
            }
            Navigator.of(ctx).pop(raw);
          }

          return Dialog(
            backgroundColor: Colors.transparent,
            child: GlassCard(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Text(
                    'Base URL Server',
                    style: Theme.of(ctx).textTheme.titleLarge,
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    controller: controller,
                    keyboardType: TextInputType.url,
                    decoration: const InputDecoration(
                      labelText: 'Base URL',
                      hintText: 'http://10.0.2.2:8081',
                    ),
                  ),
                  if (error != null) ...[
                    const SizedBox(height: 8),
                    Text(
                      error!,
                      style: Theme.of(ctx).textTheme.bodySmall
                          ?.copyWith(color: Theme.of(ctx).colorScheme.error),
                    ),
                  ],
                  const SizedBox(height: 20),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.end,
                    children: [
                      AppButton(
                        label: 'Batal',
                        variant: AppButtonVariant.ghost,
                        onPressed: () => Navigator.of(ctx).pop(),
                      ),
                      const SizedBox(width: 8),
                      AppButton(
                        label: 'Simpan',
                        variant: AppButtonVariant.primary,
                        onPressed: submit,
                      ),
                    ],
                  ),
                ],
              ),
            ),
          );
        },
      ),
    );

    controller.dispose();
    if (newUrl == null || newUrl == current || !context.mounted) return;

    await ref.read(sessionStoreProvider).saveBaseUrl(newUrl);
    ref.read(baseUrlProvider.notifier).state = newUrl;

    // Muat ulang semua data dari server baru.
    ref.invalidate(authStatusProvider);
    ref.invalidate(dashboardProvider);
    ref.invalidate(logsProvider);
    ref.invalidate(feedingSchedulesProvider);
    ref.invalidate(waterSchedulesProvider);
    ref.invalidate(notificationsProvider);

    if (context.mounted) {
      ScaffoldMessenger.of(context)
        ..clearSnackBars()
        ..showSnackBar(
          const SnackBar(content: Text('Base URL disimpan. Menyambung ulang…')),
        );
    }
  }
}

class _Row extends StatelessWidget {
  const _Row({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        Text(label, style: theme.textTheme.bodyMedium),
        Flexible(
          child: Text(
            value,
            textAlign: TextAlign.end,
            overflow: TextOverflow.ellipsis,
            style: theme.textTheme.bodySmall,
          ),
        ),
      ],
    );
  }
}
