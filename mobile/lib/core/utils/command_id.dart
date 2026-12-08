import 'dart:math';

/// ID perintah unik untuk aksi aktuator — backend menyimpannya sebagai
/// jejak korelasi (command_id di log pakan & ganti air).
String newCommandId() {
  final time = DateTime.now().millisecondsSinceEpoch.toRadixString(36);
  final rand = Random.secure().nextInt(0xFFFFFF).toRadixString(36);
  return 'cmd-$time-$rand';
}
