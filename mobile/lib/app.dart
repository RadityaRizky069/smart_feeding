import 'package:material_ui/material_ui.dart';

import 'core/theme/app_theme.dart';
import 'features/auth/login_page.dart';

/// Root aplikasi AquaSense.
class AquaSenseApp extends StatelessWidget {
  const AquaSenseApp({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'AquaSense',
      debugShowCheckedModeBanner: false,
      theme: AppTheme.light(),
      darkTheme: AppTheme.dark(),
      // Default gelap — sama dengan web (`data-theme="dark"`).
      themeMode: ThemeMode.dark,
      home: const LoginPage(),
    );
  }
}
