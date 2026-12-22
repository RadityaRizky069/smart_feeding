import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'core/network/api_client.dart';
import 'core/theme/app_theme.dart';
import 'features/auth/auth_controller.dart';
import 'features/auth/login_page.dart';
import 'features/realtime/realtime_providers.dart';
import 'features/shell/app_shell.dart';
import 'shared/widgets/app_background.dart';
import 'shared/widgets/brand_logo.dart';

/// Root aplikasi AquaSense Mobile — disinkronkan 1:1 dengan tema web V6/V7.
class AquaSenseApp extends ConsumerWidget {
  const AquaSenseApp({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final themeMode = ref.watch(themeModeProvider);

    return MaterialApp(
      title: 'AquaSense',
      debugShowCheckedModeBanner: false,
      theme: AppTheme.light(),
      darkTheme: AppTheme.dark(),
      themeMode: themeMode,
      home: const RootGate(),
    );
  }
}

/// Memilih layar berdasarkan sesi: cek token → /api/auth/status.
class RootGate extends ConsumerWidget {
  const RootGate({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final status = ref.watch(authStatusProvider);

    return switch (status) {
      AsyncData(:final value) when value?.authenticated == true =>
        const AppShell(),
      AsyncLoading() => const _Splash(),
      AsyncError(:final error) => LoginPage(
        connectionError: _connectionMessage(error),
        onRetry: () => ref.invalidate(authStatusProvider),
      ),
      _ => const LoginPage(),
    };
  }

  String _connectionMessage(Object error) {
    if (error is ApiFailure) {
      return '${error.message}. Periksa alamat server dan pastikan backend '
          'AquaSense berjalan, lalu coba lagi.';
    }
    return 'Tidak dapat menghubungi server AquaSense. Periksa jaringan, '
        'alamat server, dan pastikan backend berjalan.';
  }
}

class _Splash extends StatelessWidget {
  const _Splash();

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;

    return Scaffold(
      body: AppBackground(
        child: Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Container(
                width: 64,
                height: 64,
                decoration: BoxDecoration(
                  shape: BoxShape.circle,
                  color: isDark
                      ? const Color(0x24FFFFFF)
                      : const Color(0x8FFFFFFF),
                  border: Border.all(
                    color: isDark
                        ? const Color(0x47FFFFFF)
                        : const Color(0xCCFFFFFF),
                  ),
                ),
                child: const Center(child: BrandLogo(size: 32)),
              ),
              const SizedBox(height: 16),
              Text('AquaSense', style: theme.textTheme.titleLarge),
              const SizedBox(height: 4),
              Text(
                'Smart Aquarium, Smarter Living.',
                style: theme.textTheme.bodySmall,
              ),
              const SizedBox(height: 20),
              const SizedBox(
                width: 22,
                height: 22,
                child: CircularProgressIndicator(strokeWidth: 2),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
