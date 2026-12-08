import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';
import '../../shared/widgets/glass_card.dart';

/// Pengaturan — placeholder Fase 1. Fase 2 menambah: base URL server,
/// sesi login (logout), dan mode tema gelap/terang.
class SettingsPage extends StatelessWidget {
  const SettingsPage({super.key});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 96),
      children: [
        Text('Pengaturan', style: theme.textTheme.headlineSmall),
        const SizedBox(height: 16),
        GlassCard(
          child: Column(
            children: [
              _Row(label: 'Tema', value: 'Gelap', theme: theme),
              const Divider(height: 20),
              _Row(label: 'Server', value: 'Belum terhubung', theme: theme),
              const Divider(height: 20),
              _Row(
                label: 'Versi aplikasi',
                value: 'Fase 1 (MVP)',
                theme: theme,
              ),
            ],
          ),
        ),
        const SizedBox(height: 12),
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('Tentang', style: theme.textTheme.titleMedium),
              const SizedBox(height: 6),
              Text(
                'AquaSense — aplikasi Android untuk monitoring & kontrol '
                'smart aquarium. Menyambung ke backend Axum via REST dan '
                'WebSocket.',
                style: theme.textTheme.bodySmall,
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class _Row extends StatelessWidget {
  const _Row({required this.label, required this.value, required this.theme});

  final String label;
  final String value;
  final ThemeData theme;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        Text(label, style: theme.textTheme.bodyMedium),
        Text(
          value,
          style: theme.textTheme.bodySmall?.copyWith(
            color: AppTokens.textMutedDark,
          ),
        ),
      ],
    );
  }
}
