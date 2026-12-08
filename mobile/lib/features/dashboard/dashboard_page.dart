import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';

/// Beranda — placeholder Fase 1. Fase 2 mengisi dengan data dashboard
/// dari GET /api/dashboard + event WebSocket.
class DashboardPage extends StatelessWidget {
  const DashboardPage({super.key});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 96),
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text('Beranda', style: theme.textTheme.headlineSmall),
            const StatusBadge(label: 'MODE DEMO', tone: StatusTone.info),
          ],
        ),
        const SizedBox(height: 16),
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Kolam Utama', style: theme.textTheme.titleLarge),
                  const StatusBadge(
                    label: 'MENUNGGU',
                    tone: StatusTone.warning,
                  ),
                ],
              ),
              const SizedBox(height: 8),
              Text(
                'Ringkasan sensor (suhu, pH, TDS, level air) dan status '
                'perangkat akan tampil di sini setelah koneksi REST + '
                'WebSocket aktif — Fase 2.',
                style: theme.textTheme.bodySmall,
              ),
            ],
          ),
        ),
        const SizedBox(height: 12),
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('Kolam', style: theme.textTheme.titleMedium),
              const SizedBox(height: 6),
              Text(
                'Daftar akuarium dari GET /api/aquariums muncul sebagai '
                'kartu di bagian ini.',
                style: theme.textTheme.bodySmall,
              ),
            ],
          ),
        ),
      ],
    );
  }
}
