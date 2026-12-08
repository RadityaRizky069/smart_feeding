import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';

/// Kontrol — placeholder Fase 1. Fase 2 mengisi aksi feeder & ganti air
/// (POST /api/feeding/execute, POST /api/water-change/execute).
class ControlPage extends StatelessWidget {
  const ControlPage({super.key});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 96),
      children: [
        Text('Kontrol', style: theme.textTheme.headlineSmall),
        const SizedBox(height: 16),
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Pemberian Pakan', style: theme.textTheme.titleMedium),
                  const StatusBadge(label: 'SIAP', tone: StatusTone.success),
                ],
              ),
              const SizedBox(height: 6),
              Text(
                'Jalankan feeder sekarang atau atur jadwal pakan harian.',
                style: theme.textTheme.bodySmall,
              ),
              const SizedBox(height: 14),
              AppButton(
                label: 'Beri Pakan Sekarang',
                icon: Icons.pets_outlined,
                variant: AppButtonVariant.primary,
                onPressed: null, // aktif di Fase 2
              ),
            ],
          ),
        ),
        const SizedBox(height: 12),
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Ganti Air', style: theme.textTheme.titleMedium),
                  const StatusBadge(label: 'SIAP', tone: StatusTone.success),
                ],
              ),
              const SizedBox(height: 6),
              Text(
                'Alur drain → isi → verifikasi level air otomatis.',
                style: theme.textTheme.bodySmall,
              ),
              const SizedBox(height: 14),
              AppButton(
                label: 'Mulai Ganti Air',
                icon: Icons.waves_outlined,
                onPressed: null, // aktif di Fase 2
              ),
            ],
          ),
        ),
      ],
    );
  }
}
