import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/config/app_config.dart';
import '../../core/storage/session_store.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import '../auth/auth_controller.dart';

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
              _Row(label: 'Base URL', value: baseUrl),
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
              const _Row(label: 'Fase', value: '2 — Auth & Realtime'),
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
