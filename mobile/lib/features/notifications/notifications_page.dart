import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../core/utils/time_fmt.dart';
import '../../models/notification.dart';
import '../../shared/widgets/app_background.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import '../realtime/realtime_providers.dart';

/// Daftar notifikasi — GET /api/notifications (unread_count + items).
final notificationsProvider = FutureProvider<NotificationsResponse>(
  (ref) => ref.read(aquasenseApiProvider).notifications(),
);

/// Notifications — bergaya Neutral Liquid Glass 1:1 dengan web.
class NotificationsPage extends ConsumerStatefulWidget {
  const NotificationsPage({super.key});

  @override
  ConsumerState<NotificationsPage> createState() => _NotificationsPageState();
}

class _NotificationsPageState extends ConsumerState<NotificationsPage> {
  void _toast(ToastKind kind, String title, String body) {
    ref.read(toastProvider.notifier).state = AppToast(
      kind: kind,
      title: title,
      body: body,
    );
  }

  Future<void> _markRead(NotificationItem item) async {
    if (item.isRead) return;
    try {
      await ref.read(aquasenseApiProvider).markNotificationRead(item.id);
      final unread = ref.read(unreadCountProvider);
      ref.read(unreadCountProvider.notifier).state =
          unread > 0 ? unread - 1 : 0;
      ref.invalidate(notificationsProvider);
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal', e.message);
    }
  }

  Future<void> _markAll() async {
    try {
      await ref.read(aquasenseApiProvider).markAllNotificationsRead();
      ref.read(unreadCountProvider.notifier).state = 0;
      ref.invalidate(notificationsProvider);
      _toast(
        ToastKind.success,
        'Notifikasi',
        'Semua notifikasi ditandai sudah dibaca.',
      );
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal', e.message);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final async = ref.watch(notificationsProvider);
    final unread = ref.watch(unreadCountProvider);

    ref.listen(notificationsProvider, (prev, next) {
      final resp = next.valueOrNull;
      if (resp != null) {
        ref.read(unreadCountProvider.notifier).state = resp.unreadCount;
      }
    });

    return Scaffold(
      body: AppBackground(
        child: SafeArea(
          child: Column(
            children: [
              // Floating Glass Top Bar
              Padding(
                padding: const EdgeInsets.fromLTRB(12, 10, 12, 6),
                child: GlassCard(
                  variant: GlassVariant.clear,
                  radius: 20,
                  padding: const EdgeInsets.symmetric(
                    horizontal: 8,
                    vertical: 6,
                  ),
                  child: Row(
                    children: [
                      IconButton(
                        icon: const Icon(Icons.arrow_back_rounded, size: 20),
                        onPressed: () => Navigator.of(context).pop(),
                      ),
                      Expanded(
                        child: Text(
                          'Notifications',
                          style: theme.textTheme.titleMedium,
                        ),
                      ),
                      if (unread > 0)
                        AppButton(
                          label: 'Tandai Semua',
                          small: true,
                          onPressed: _markAll,
                        ),
                    ],
                  ),
                ),
              ),
              Expanded(
                child: RefreshIndicator(
                  onRefresh: () async => ref.invalidate(notificationsProvider),
                  child: async.when(
                    loading: () => const Center(
                      child: CircularProgressIndicator(strokeWidth: 2),
                    ),
                    error: (e, _) => ListView(
                      padding: const EdgeInsets.all(16),
                      children: [
                        GlassCard(
                          child: Text('Gagal memuat notifikasi: $e'),
                        ),
                      ],
                    ),
                    data: (resp) {
                      if (resp.items.isEmpty) {
                        return ListView(
                          padding: const EdgeInsets.all(16),
                          children: [
                            GlassCard(
                              variant: GlassVariant.sheer,
                              child: Text(
                                'Belum ada notifikasi. Peringatan sensor & status perangkat akan muncul di sini.',
                                style: theme.textTheme.bodySmall,
                              ),
                            ),
                          ],
                        );
                      }
                      return ListView.separated(
                        padding: const EdgeInsets.fromLTRB(16, 10, 16, 28),
                        itemCount: resp.items.length,
                        separatorBuilder: (_, _) => const SizedBox(height: 10),
                        itemBuilder: (context, i) => _NotificationTile(
                          item: resp.items[i],
                          onTap: () => _markRead(resp.items[i]),
                        ),
                      );
                    },
                  ),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _NotificationTile extends StatelessWidget {
  const _NotificationTile({required this.item, required this.onTap});

  final NotificationItem item;
  final VoidCallback onTap;

  StatusTone get _tone => switch (item.severity) {
    'critical' => StatusTone.danger,
    'warning' => StatusTone.warning,
    _ => StatusTone.info,
  };

  IconData get _icon => switch (item.severity) {
    'critical' => Icons.error_outline_rounded,
    'warning' => Icons.warning_amber_rounded,
    _ => Icons.notifications_none_rounded,
  };

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final color = statusColor(context, _tone);

    return Opacity(
      opacity: item.isRead ? 0.58 : 1.0,
      child: GlassCard(
        variant: item.isRead ? GlassVariant.sheer : GlassVariant.frosted,
        padding: const EdgeInsets.all(16),
        radius: 20,
        onTap: onTap,
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Icon(_icon, size: 20, color: color),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Row(
                    children: [
                      Expanded(
                        child: Text(
                          item.title,
                          style: theme.textTheme.titleSmall?.copyWith(
                            fontWeight: item.isRead
                                ? FontWeight.w400
                                : FontWeight.w600,
                          ),
                          overflow: TextOverflow.ellipsis,
                        ),
                      ),
                      if (!item.isRead) ...[
                        const SizedBox(width: 6),
                        Container(
                          width: 7,
                          height: 7,
                          decoration: BoxDecoration(
                            color: color,
                            shape: BoxShape.circle,
                          ),
                        ),
                      ],
                    ],
                  ),
                  const SizedBox(height: 4),
                  Text(item.message, style: theme.textTheme.bodySmall),
                  if (item.createdAt != null) ...[
                    const SizedBox(height: 6),
                    Text(
                      fmtDateTime(item.createdAt!),
                      style: theme.textTheme.labelSmall,
                    ),
                  ],
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
