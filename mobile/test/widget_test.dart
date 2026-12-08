import 'package:flutter_test/flutter_test.dart';

import 'package:aquasense_mobile/app.dart';

void main() {
  testWidgets('tampil layar masuk', (WidgetTester tester) async {
    await tester.pumpWidget(const AquaSenseApp());

    expect(find.text('AquaSense'), findsOneWidget);
    expect(find.text('Masuk Cepat (Mode Demo)'), findsOneWidget);
  });
}
