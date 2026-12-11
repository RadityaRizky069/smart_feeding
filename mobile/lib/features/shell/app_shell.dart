import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/storage/session_store.dart';
import '../../core/theme/app_tokens.dart';
import '../../models/enums.dart';
import '../../shared/widgets/app_background.dart';
import '../../shared/widgets/brand_logo.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import '../feeding/feeding_page.dart';
import '../dashboard/dashboard_page.dart';
import '../history/history_page.dart';
import '../monitoring/monitoring_page.dart';
import '../notifications/notifications_page.dart';
import '../realtime/realtime_providers.dart';
import '../realtime/realtime_service.dart';
import '../schedules/schedules_page.dart';
import '../settings/settings_page.dart';
import '../water/water_management_page.dart';

class _NavItem {
  const _NavItem({
    required this.index,
    required this.title,
    required this.shortLabel,
    required this.icon,
  });

  final int index;
  final String title;
  final String shortLabel;
  final IconData icon;
}

const _kAllNavItems = <_NavItem>[
  _NavItem(index: 0, title: 'Overview', shortLabel: 'Overview', icon: Icons.grid_view_rounded),
  _NavItem(index: 1, title: 'Monitoring', shortLabel: 'Monitor', icon: Icons.show_chart_rounded),
  _NavItem(index: 2, title: 'Feeding', shortLabel: 'Feeding', icon: Icons.set_meal_outlined),
  _NavItem(index: 3, title: 'Water', shortLabel: 'Water', icon: Icons.water_drop_outlined),
  _NavItem(index: 4, title: 'Schedules', shortLabel: 'Jadwal', icon: Icons.calendar_today_outlined),
  _NavItem(index: 5, title: 'History', shortLabel: 'History', icon: Icons.format_list_bulleted_rounded),
  _NavItem(index: 6, title: 'Settings', shortLabel: 'Settings', icon: Icons.settings_outlined),
];

/// Kerangka utama AquaSense Mobile — disamakan 1:1 dengan layout mobile Web V6/V7:
/// - Floating Liquid Glass Top Bar (menu drawer, judul halaman, status koneksi, lonceng, avatar)
/// - Floating Smoke Glass Navigation Drawer (7 halaman identik dengan sidebar web)
/// - Floating Liquid Glass Bottom Pill Bar (5 tab harian utama yang ergonomis di jempol)
class AppShell extends ConsumerStatefulWidget {
  const AppShell({super.key});

  static const routeName = '/shell';

  @override
  ConsumerState<AppShell> createState() => _AppShellState();
}

class _AppShellState extends ConsumerState<AppShell> {
  final _scaffoldKey = GlobalKey<ScaffoldState>();

  static const _pages = <Widget>[
    DashboardPage(),
    MonitoringPage(),
    FeedingPage(),
    WaterManagementPage(),
    SchedulesPage(embedded: true),
    HistoryPage(),
    SettingsPage(),
  ];

  // 5 tab cepat pada bottom bar (Schedules & Settings juga 1 ketuk dari Glass Drawer / Top Bar)
  static const _bottomIndices = [0, 1, 2, 3, 5];

  @override
  void initState() {
    super.initState();
    ref.read(realtimeProvider).start();
  }

  void _showToast(AppToast toast) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final color = switch (toast.kind) {
      ToastKind.success =>
        isDark ? AppTokens.successDark : AppTokens.successLight,
      ToastKind.warning =>
        isDark ? AppTokens.warningDark : AppTokens.warningLight,
      ToastKind.danger =>
        isDark ? AppTokens.dangerDark : AppTokens.dangerLight,
      ToastKind.info =>
        isDark ? AppTokens.textPrimaryDark : AppTokens.textPrimaryLight,
    };

    ScaffoldMessenger.of(context)
      ..clearSnackBars()
      ..showSnackBar(
        SnackBar(
          backgroundColor: Colors.transparent,
          elevation: 0,
          behavior: SnackBarBehavior.floating,
          margin: const EdgeInsets.fromLTRB(14, 0, 14, 16),
          content: GlassCard(
            variant: GlassVariant.smoke,
            radius: 20,
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 13),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Container(
                  width: 3,
                  height: 34,
                  decoration: BoxDecoration(
                    color: color,
                    borderRadius: BorderRadius.circular(999),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Text(
                        toast.title,
                        style: Theme.of(context).textTheme.titleSmall,
                      ),
                      const SizedBox(height: 2),
                      Text(
                        toast.body,
                        style: Theme.of(context).textTheme.bodySmall,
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

  void _selectNav(int index) {
    ref.read(shellNavIndexProvider.notifier).state = index;
    if (_scaffoldKey.currentState?.isDrawerOpen == true) {
      Navigator.of(context).pop();
    }
  }

  @override
  Widget build(BuildContext context) {
    ref.listen(toastProvider, (previous, next) {
      if (next != null) {
        _showToast(next);
        ref.read(toastProvider.notifier).state = null;
      }
    });

    final navIndex = ref.watch(shellNavIndexProvider).clamp(0, _pages.length - 1);
    final connected = ref.watch(wsConnectedProvider);
    final stale = ref.watch(dataStaleProvider);
    final unread = ref.watch(unreadCountProvider);
    final device = ref.watch(deviceProvider);
    final user = ref.watch(sessionStoreProvider).user;
    final currentNav = _kAllNavItems[navIndex];

    final initials = (user?.displayName ?? user?.username ?? 'A')
        .trim()
        .isNotEmpty
        ? (user?.displayName ?? user?.username ?? 'A').trim()[0].toUpperCase()
        : 'A';

    return Scaffold(
      key: _scaffoldKey,
      extendBody: true,
      drawer: _GlassNavigationDrawer(
        activeIndex: navIndex,
        deviceName: device?.name ?? 'AquaSense Hub Pro',
        deviceOnline: device?.isOnline ?? connected,
        isSimulated: device?.mode != DeviceMode.hardware,
        onSelect: _selectNav,
      ),
      body: AppBackground(
        child: SafeArea(
          bottom: false,
          child: Column(
            children: [
              // ── Floating Liquid Glass Top Bar (identik dengan .topbar web 390px) ──
              Padding(
                padding: const EdgeInsets.fromLTRB(12, 10, 12, 4),
                child: GlassCard(
                  variant: GlassVariant.clear,
                  radius: 20,
                  padding: const EdgeInsets.symmetric(
                    horizontal: 10,
                    vertical: 7,
                  ),
                  child: Row(
                    children: [
                      _CircleGlassIconButton(
                        icon: Icons.menu_rounded,
                        tooltip: 'Menu navigasi',
                        onTap: () => _scaffoldKey.currentState?.openDrawer(),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: Text(
                          currentNav.title,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: Theme.of(context).textTheme.titleMedium,
                        ),
                      ),
                      const SizedBox(width: 6),
                      if (!connected)
                        const StatusBadge(
                          label: 'Terputus',
                          tone: StatusTone.danger,
                        )
                      else if (stale)
                        const StatusBadge(
                          label: 'Menunggu',
                          tone: StatusTone.warning,
                        )
                      else
                        const StatusBadge(
                          label: 'Terhubung',
                          tone: StatusTone.success,
                        ),
                      const SizedBox(width: 6),
                      // Notification Bell + Badge
                      Stack(
                        clipBehavior: Clip.none,
                        children: [
                          _CircleGlassIconButton(
                            icon: Icons.notifications_none_rounded,
                            tooltip: 'Notifikasi',
                            onTap: () => Navigator.of(context).push(
                              MaterialPageRoute<void>(
                                builder: (_) => const NotificationsPage(),
                              ),
                            ),
                          ),
                          if (unread > 0)
                            Positioned(
                              right: -1,
                              top: -2,
                              child: Container(
                                padding: const EdgeInsets.symmetric(
                                  horizontal: 5,
                                  vertical: 1.5,
                                ),
                                decoration: BoxDecoration(
                                  color: const Color(0xFFE05252),
                                  borderRadius: BorderRadius.circular(999),
                                ),
                                child: Text(
                                  unread > 99 ? '99+' : '$unread',
                                  style: const TextStyle(
                                    color: Colors.white,
                                    fontSize: 10,
                                    fontWeight: FontWeight.w600,
                                  ),
                                ),
                              ),
                            ),
                        ],
                      ),
                      const SizedBox(width: 6),
                      // Profile Avatar Pill -> buka Settings
                      GestureDetector(
                        onTap: () => _selectNav(6),
                        child: Container(
                          width: 38,
                          height: 38,
                          decoration: BoxDecoration(
                            shape: BoxShape.circle,
                            color: Theme.of(context).brightness ==
                                    Brightness.dark
                                ? const Color(0x16FFFFFF)
                                : const Color(0x75FFFFFF),
                            border: Border.all(
                              color: Theme.of(context).brightness ==
                                      Brightness.dark
                                  ? const Color(0x28FFFFFF)
                                  : const Color(0x24121418),
                            ),
                          ),
                          alignment: Alignment.center,
                          child: Text(
                            initials,
                            style: Theme.of(context).textTheme.labelLarge,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ),

              // ── Halaman Aktif ──
              Expanded(
                child: IndexedStack(index: navIndex, children: _pages),
              ),
            ],
          ),
        ),
      ),

      // ── Floating Neutral Liquid Glass Bottom Dock ──
      bottomNavigationBar: SafeArea(
        top: false,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(12, 0, 12, 10),
          child: GlassCard(
            variant: GlassVariant.smoke,
            radius: 26,
            padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 6),
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceAround,
              children: [
                for (final idx in _bottomIndices)
                  _BottomDockItem(
                    item: _kAllNavItems[idx],
                    active: navIndex == idx,
                    onTap: () => _selectNav(idx),
                  ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _CircleGlassIconButton extends StatelessWidget {
  const _CircleGlassIconButton({
    required this.icon,
    required this.onTap,
    this.tooltip,
  });

  final IconData icon;
  final VoidCallback onTap;
  final String? tooltip;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final btn = Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(999),
        child: Container(
          width: 38,
          height: 38,
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            color: isDark ? const Color(0x10FFFFFF) : const Color(0x66FFFFFF),
            border: Border.all(
              color: isDark
                  ? const Color(0x1FFFFFFF)
                  : const Color(0x1E121418),
            ),
          ),
          child: Icon(
            icon,
            size: 19,
            color: Theme.of(context).colorScheme.onSurface,
          ),
        ),
      ),
    );
    return tooltip == null ? btn : Tooltip(message: tooltip!, child: btn);
  }
}

class _BottomDockItem extends StatelessWidget {
  const _BottomDockItem({
    required this.item,
    required this.active,
    required this.onTap,
  });

  final _NavItem item;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final fg = active
        ? (isDark ? Colors.white : const Color(0xFF121418))
        : (isDark ? AppTokens.textSecondaryDark : AppTokens.textSecondaryLight);

    return Expanded(
      child: GestureDetector(
        onTap: onTap,
        behavior: HitTestBehavior.opaque,
        child: AnimatedContainer(
          duration: AppTokens.durationIn,
          curve: AppTokens.easeFluid,
          padding: const EdgeInsets.symmetric(vertical: 7, horizontal: 4),
          decoration: BoxDecoration(
            color: active
                ? (isDark ? const Color(0x1FFFFFFF) : const Color(0x16121418))
                : Colors.transparent,
            borderRadius: BorderRadius.circular(20),
            border: active
                ? Border.all(
                    color: isDark
                        ? const Color(0x2BFFFFFF)
                        : const Color(0x1F121418),
                  )
                : null,
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(item.icon, size: 20, color: fg),
              const SizedBox(height: 3),
              Text(
                item.shortLabel,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: TextStyle(
                  fontSize: 11,
                  fontWeight: active ? FontWeight.w600 : FontWeight.w400,
                  color: fg,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

class _GlassNavigationDrawer extends StatelessWidget {
  const _GlassNavigationDrawer({
    required this.activeIndex,
    required this.deviceName,
    required this.deviceOnline,
    required this.isSimulated,
    required this.onSelect,
  });

  final int activeIndex;
  final String deviceName;
  final bool deviceOnline;
  final bool isSimulated;
  final ValueChanged<int> onSelect;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;

    return Drawer(
      backgroundColor: Colors.transparent,
      elevation: 0,
      width: 276,
      child: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(12),
          child: GlassCard(
            variant: GlassVariant.smoke,
            radius: 28,
            padding: const EdgeInsets.fromLTRB(14, 18, 14, 14),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                // Brand Header (identik dengan sidebar web)
                Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 8),
                  child: Row(
                    children: [
                      Container(
                        width: 36,
                        height: 36,
                        decoration: BoxDecoration(
                          shape: BoxShape.circle,
                          color: isDark
                              ? const Color(0x14FFFFFF)
                              : const Color(0x75FFFFFF),
                          border: Border.all(
                            color: isDark
                                ? const Color(0x26FFFFFF)
                                : const Color(0x22121418),
                          ),
                        ),
                        child: const Center(child: BrandLogo(size: 20)),
                      ),
                      const SizedBox(width: 11),
                      Text(
                        'AquaSense',
                        style: theme.textTheme.titleMedium?.copyWith(
                          fontSize: 17,
                        ),
                      ),
                    ],
                  ),
                ),
                const SizedBox(height: 18),

                // 7 Menu Navigasi Identik dengan Sidebar Web
                Expanded(
                  child: ListView(
                    padding: EdgeInsets.zero,
                    children: [
                      for (final item in _kAllNavItems)
                        Padding(
                          padding: const EdgeInsets.only(bottom: 4),
                          child: _DrawerNavTile(
                            item: item,
                            active: activeIndex == item.index,
                            onTap: () => onSelect(item.index),
                          ),
                        ),
                    ],
                  ),
                ),

                const Divider(height: 20),

                // Footer Device Status (identik dengan bagian bawah sidebar web)
                Padding(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 10,
                    vertical: 6,
                  ),
                  child: Row(
                    children: [
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              deviceName,
                              maxLines: 1,
                              overflow: TextOverflow.ellipsis,
                              style: theme.textTheme.bodySmall?.copyWith(
                                color: theme.colorScheme.onSurface,
                                fontWeight: FontWeight.w500,
                              ),
                            ),
                            Text(
                              isSimulated ? 'Mode Simulasi' : 'Mode Hardware',
                              style: theme.textTheme.labelSmall,
                            ),
                          ],
                        ),
                      ),
                      Container(
                        width: 8,
                        height: 8,
                        decoration: BoxDecoration(
                          shape: BoxShape.circle,
                          color: statusColor(
                            context,
                            deviceOnline
                                ? StatusTone.success
                                : StatusTone.danger,
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

class _DrawerNavTile extends StatelessWidget {
  const _DrawerNavTile({
    required this.item,
    required this.active,
    required this.onTap,
  });

  final _NavItem item;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final fg = active
        ? (isDark ? Colors.white : const Color(0xFF121418))
        : (isDark ? AppTokens.textSecondaryDark : AppTokens.textSecondaryLight);

    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(14),
        child: AnimatedContainer(
          duration: AppTokens.durationIn,
          curve: AppTokens.easeFluid,
          height: 44,
          padding: const EdgeInsets.symmetric(horizontal: 12),
          decoration: BoxDecoration(
            color: active
                ? (isDark ? const Color(0x1EFFFFFF) : const Color(0x16121418))
                : Colors.transparent,
            borderRadius: BorderRadius.circular(14),
            border: active
                ? Border.all(
                    color: isDark
                        ? const Color(0x2EFFFFFF)
                        : const Color(0x1F121418),
                  )
                : null,
          ),
          child: Row(
            children: [
              Icon(item.icon, size: 19, color: fg),
              const SizedBox(width: 12),
              Text(
                item.title,
                style: TextStyle(
                  fontSize: 14.2,
                  fontWeight: active ? FontWeight.w600 : FontWeight.w400,
                  color: fg,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
