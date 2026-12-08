import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../core/utils/time_fmt.dart';
import '../../models/notification.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import '../realtime/realtime_providers.dart';

/// Daftar notifikasi — GET /api/notifications (unread_count + items).
final notificationsProvider = FutureProvider<NotificationsResponse>(
  (ref) => ref.read(aquasenseApiProvider).notifications(),
);

/// Notifikasi — push dari lencana "BARU" di Beranda.
/// Ketuk item untuk menandai sudah dibaca; aksi "Tandai semua" di AppBar.
class NotificationsPage extends ConsumerStatefulWidget {
  const NotificationsPage({super.key});

  @override
  ConsumerState<NotificationsPage> createState() => _NotificationsPageState();
}

class _NotificationsPageState extends ConsumerState<NotificationsPage> {
  void _snack(String message, {bool error = false}) {
    if (!mounted) return;
    ScaffoldMessenger.of(context)
      ..clearSnackBars()
      ..showSnackBar(
        SnackBar(
          content: Text(message),
          backgroundColor: error ? const Color(0xCCB91C1C) : null,
        ),
      );
  }

  Future<void> _markRead(NotificationItem item) async {
    if (item.isRead) return;
    try {
      await ref.read(aquasenseApiProvider).markNotificationRead(item.id);
      final unread = ref.read(unreadCountProvider);
      ref.read(unreadCountProvider.notifier).state = unread > 0
          ? unread - 1
          : 0;
      ref.invalidate(notificationsProvider);
    } on ApiFailure catch (e) {
      _snack(e.message, error: true);
    }
  }

  Future<void> _markAll() async {
    try {
      await ref.read(aquasenseApiProvider).markAllNotificationsRead();
      ref.read(unreadCountProvider.notifier).state = 0;
      ref.invalidate(notificationsProvider);
    } on ApiFailure catch (e) {
      _snack(e.message, error: true);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final async = ref.watch(notificationsProvider);
    final unread = ref.watch(unreadCountProvider);

    // Sinkronkan hitungan badge dengan hasil server setiap fetch selesai.
    ref.listen(notificationsProvider, (prev, next) {
      final resp = next.valueOrNull;
      if (resp != null) {
        ref.read(unreadCountProvider.notifier).state = resp.unreadCount;
      }
    });

    return Scaffold(
      appBar: AppBar(
        title: const Text('Notifikasi'),
        actions: [
          if (unread > 0)
            TextButton(onPressed: _markAll, child: const Text('Tandai semua')),
        ],
      ),
      body: async.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (e, _) => ListView(
          padding: const EdgeInsets.all(16),
          children: [GlassCard(child: Text('Gagal memuat notifikasi: $e'))],
        ),
        data: (resp) {
          if (resp.items.isEmpty) {
            return ListView(
              padding: const EdgeInsets.all(16),
              children: [
                GlassCard(
                  child: Text(
                    'Belum ada notifikasi. Peringatan sensor & status '
                    'perangkat akan muncul di sini.',
                    style: theme.textTheme.bodySmall,
                  ),
                ),
              ],
            );
          }
          return ListView.separated(
            padding: const EdgeInsets.fromLTRB(16, 8, 16, 24),
            itemCount: resp.items.length,
            separatorBuilder: (_, _) => const SizedBox(height: 10),
            itemBuilder: (context, i) => _NotificationTile(
              item: resp.items[i],
              theme: theme,
              onTap: () => _markRead(resp.items[i]),
            ),
          );
        },
      ),
    );
  }
}

class _NotificationTile extends StatelessWidget {
  const _NotificationTile({
    required this.item,
    required this.theme,
    required this.onTap,
  });

  final NotificationItem item;
  final ThemeData theme;
  final VoidCallback onTap;

  StatusTone get _tone => switch (item.severity) {
    'critical' => StatusTone.danger,
    'warning' => StatusTone.warning,
    _ => StatusTone.info,
  };

  IconData get _icon => switch (item.severity) {
    'critical' => Icons.error_outline,
    'warning' => Icons.warning_amber_outlined,
    _ => Icons.info_outline,
  };

  @override
  Widget build(BuildContext context) {
    final color = statusColor(context, _tone);
    final content = Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          children: [
            Icon(_icon, size: 18, color: color),
            const SizedBox(width: 8),
            Expanded(
              child: Text(
                item.title,
                style: theme.textTheme.titleSmall?.copyWith(
                  fontWeight: item.isRead ? FontWeight.w500 : FontWeight.w700,
                ),
                overflow: TextOverflow.ellipsis,
              ),
            ),
            if (!item.isRead) ...[
              const SizedBox(width: 6),
              Icon(Icons.circle, size: 7, color: color),
              const SizedBox(width: 6),
            ],
            if (item.createdAt != null)
              Text(
                fmtDateTime(item.createdAt!),
                style: theme.textTheme.labelSmall,
              ),
          ],
        ),
        const SizedBox(height: 4),
        Text(item.message, style: theme.textTheme.bodySmall),
      ],
    );

    return Opacity(
      opacity: item.isRead ? 0.62 : 1,
      child: GestureDetector(
        onTap: onTap,
        child: GlassCard(padding: const EdgeInsets.all(14), child: content),
      ),
    );
  }
}
