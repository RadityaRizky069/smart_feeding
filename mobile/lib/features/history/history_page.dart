import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';

/// Riwayat — placeholder Fase 1. Fase 2 mengisi log dari
/// GET /api/logs (filter aksi & aquarium_id).
class HistoryPage extends StatelessWidget {
  const HistoryPage({super.key});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 96),
      children: [
        Text('Riwayat', style: theme.textTheme.headlineSmall),
        const SizedBox(height: 16),
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Aktivitas', style: theme.textTheme.titleMedium),
                  const StatusBadge(label: '0 ENTRI', tone: StatusTone.neutral),
                ],
              ),
              const SizedBox(height: 6),
              Text(
                'Log pemberian pakan, ganti air, dan perangkat akan '
                'muncul di sini — Fase 2.',
                style: theme.textTheme.bodySmall,
              ),
            ],
          ),
        ),
      ],
    );
  }
}
