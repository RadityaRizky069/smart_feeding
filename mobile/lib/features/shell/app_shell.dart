import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_background.dart';
import '../control/control_page.dart';
import '../dashboard/dashboard_page.dart';
import '../history/history_page.dart';
import '../realtime/realtime_providers.dart';
import '../realtime/realtime_service.dart';
import '../settings/settings_page.dart';

/// Kerangka utama setelah login: latar gradient + bottom navigation
/// (Beranda / Kontrol / Riwayat / Pengaturan). Memulai koneksi
/// realtime dan menampilkan toast dari event WS.
class AppShell extends ConsumerStatefulWidget {
  const AppShell({super.key});

  static const routeName = '/shell';

  @override
  ConsumerState<AppShell> createState() => _AppShellState();
}

class _AppShellState extends ConsumerState<AppShell> {
  int _index = 0;

  static const _pages = [
    DashboardPage(),
    ControlPage(),
    HistoryPage(),
    SettingsPage(),
  ];

  @override
  void initState() {
    super.initState();
    // Sambungkan WebSocket + mulai pantau stale (ws.rs: start_realtime_client).
    ref.read(realtimeProvider).start();
  }

  void _showToast(AppToast toast) {
    final color = switch (toast.kind) {
      ToastKind.success => const Color(0xFF7EE4B2),
      ToastKind.warning => const Color(0xFFF4CC7B),
      ToastKind.danger => const Color(0xFFF79A9A),
      ToastKind.info => const Color(0xFF60DDF5),
    };

    ScaffoldMessenger.of(context)
      ..clearSnackBars()
      ..showSnackBar(
        SnackBar(
          backgroundColor: Colors.transparent,
          elevation: 0,
          content: Container(
            padding: const EdgeInsets.all(14),
            decoration: BoxDecoration(
              color: const Color(0xF2181B1F),
              borderRadius: BorderRadius.circular(18),
              border: Border.all(color: color.withValues(alpha: 0.35)),
            ),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(Icons.circle, size: 8, color: color),
                const SizedBox(width: 10),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Text(
                        toast.title,
                        style: const TextStyle(
                          color: Colors.white,
                          fontWeight: FontWeight.w600,
                          fontSize: 14,
                        ),
                      ),
                      const SizedBox(height: 2),
                      Text(
                        toast.body,
                        style: const TextStyle(
                          color: Color(0xB3FFFFFF),
                          fontSize: 13,
                          height: 1.4,
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ),
      );
  }

  @override
  Widget build(BuildContext context) {
    // Toast dari event WS (feeding selesai, notifikasi, system alert).
    ref.listen(toastProvider, (previous, next) {
      if (next != null) {
        _showToast(next);
        ref.read(toastProvider.notifier).state = null;
      }
    });

    return Scaffold(
      extendBody: true,
      body: AppBackground(
        child: SafeArea(
          child: IndexedStack(index: _index, children: _pages),
        ),
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _index,
        onDestinationSelected: (i) => setState(() => _index = i),
        destinations: const [
          NavigationDestination(
            icon: Icon(Icons.dashboard_outlined),
            selectedIcon: Icon(Icons.dashboard),
            label: 'Beranda',
          ),
          NavigationDestination(
            icon: Icon(Icons.tune_outlined),
            selectedIcon: Icon(Icons.tune),
            label: 'Kontrol',
          ),
          NavigationDestination(
            icon: Icon(Icons.history_outlined),
            selectedIcon: Icon(Icons.history),
            label: 'Riwayat',
          ),
          NavigationDestination(
            icon: Icon(Icons.settings_outlined),
            selectedIcon: Icon(Icons.settings),
            label: 'Pengaturan',
          ),
        ],
      ),
    );
  }
}
