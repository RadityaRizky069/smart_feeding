import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'app.dart';
import 'core/config/app_config.dart';
import 'core/storage/session_store.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final prefs = await SharedPreferences.getInstance();
  final savedBaseUrl = SessionStore.readBaseUrl(prefs);

  runApp(
    ProviderScope(
      overrides: [
        sessionStoreProvider.overrideWithValue(SessionStore(prefs)),
        // Base URL dari Pengaturan dipulihkan sebelum request pertama.
        if (savedBaseUrl != null)
          baseUrlProvider.overrideWith((_) => savedBaseUrl),
      ],
      child: const AquaSenseApp(),
    ),
  );
}
