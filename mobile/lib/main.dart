import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'app.dart';
import 'core/config/app_config.dart';
import 'core/storage/session_store.dart';
import 'features/realtime/realtime_providers.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final prefs = await SharedPreferences.getInstance();
  final savedBaseUrl = SessionStore.readBaseUrl(prefs);
  final savedTheme = SessionStore.readTheme(prefs);
  final savedReduceMotion = SessionStore.readReduceMotion(prefs);

  runApp(
    ProviderScope(
      overrides: [
        sessionStoreProvider.overrideWithValue(SessionStore(prefs)),
        if (savedBaseUrl != null)
          baseUrlProvider.overrideWith((_) => savedBaseUrl),
        themeModeProvider.overrideWith(
          (_) => savedTheme == 'light' ? ThemeMode.light : ThemeMode.dark,
        ),
        reduceMotionProvider.overrideWith((_) => savedReduceMotion),
      ],
      child: const AquaSenseApp(),
    ),
  );
}
