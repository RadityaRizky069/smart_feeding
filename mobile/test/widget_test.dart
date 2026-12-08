import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'package:aquasense_mobile/app.dart';
import 'package:aquasense_mobile/core/storage/session_store.dart';

void main() {
  testWidgets('tampil layar masuk jika belum login', (WidgetTester tester) async {
    SharedPreferences.setMockInitialValues({});
    final prefs = await SharedPreferences.getInstance();

    await tester.pumpWidget(
      ProviderScope(
        overrides: [
          sessionStoreProvider.overrideWithValue(SessionStore(prefs)),
        ],
        child: const AquaSenseApp(),
      ),
    );
    // authStatusProvider: tanpa token → null → LoginPage.
    await tester.pump();
    await tester.pump();

    expect(find.text('AquaSense'), findsOneWidget);
    expect(find.text('Masuk Cepat (Mode Demo)'), findsOneWidget);
  });
}
