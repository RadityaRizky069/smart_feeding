import 'json.dart';

/// Objek dekorasi interaktif dalam Aquascape Studio — 1:1 dengan
/// `AquascapeObject` di `shared/src/models.rs`.
class AquascapeObject {
  const AquascapeObject({
    required this.id,
    required this.objectType,
    required this.category,
    required this.x,
    required this.y,
    required this.scale,
    required this.rotation,
    required this.layer,
    required this.flipX,
  });

  final String id;
  final String objectType;
  final String category; // rocks | coral | driftwood | plants | decorations
  final double x; // normalized 0.04..0.96
  final double y; // normalized 0.16..0.94
  final double scale; // 0.45..2.1
  final double rotation; // degrees -180..180
  final String layer; // background | midground | foreground
  final bool flipX;

  AquascapeObject copyWith({
    String? id,
    String? objectType,
    String? category,
    double? x,
    double? y,
    double? scale,
    double? rotation,
    String? layer,
    bool? flipX,
  }) => AquascapeObject(
    id: id ?? this.id,
    objectType: objectType ?? this.objectType,
    category: category ?? this.category,
    x: x ?? this.x,
    y: y ?? this.y,
    scale: scale ?? this.scale,
    rotation: rotation ?? this.rotation,
    layer: layer ?? this.layer,
    flipX: flipX ?? this.flipX,
  );

  factory AquascapeObject.fromJson(Map<String, dynamic> j) => AquascapeObject(
    id: str0(j['id']),
    objectType: str0(j['object_type'], 'medium_rock'),
    category: str0(j['category'], 'rocks'),
    x: dbl0(j['x'], 0.5).clamp(0.04, 0.96),
    y: dbl0(j['y'], 0.8).clamp(0.16, 0.94),
    scale: dbl0(j['scale'], 1.0).clamp(0.45, 2.1),
    rotation: dbl0(j['rotation'], 0.0).clamp(-180.0, 180.0),
    layer: switch (str0(j['layer'], 'midground')) {
      'background' => 'background',
      'foreground' => 'foreground',
      _ => 'midground',
    },
    flipX: bool0(j['flip_x']),
  );

  Map<String, dynamic> toJson() => {
    'id': id,
    'object_type': objectType,
    'category': category,
    'x': double.parse(x.toStringAsFixed(3)),
    'y': double.parse(y.toStringAsFixed(3)),
    'scale': double.parse(scale.toStringAsFixed(2)),
    'rotation': double.parse(rotation.toStringAsFixed(1)),
    'layer': layer,
    'flip_x': flipX,
  };
}

/// Respons `GET /api/aquascape` dan `PUT /api/aquascape`.
class AquascapeLayoutResponse {
  const AquascapeLayoutResponse({
    required this.deviceId,
    required this.objects,
    required this.updatedAt,
  });

  final String deviceId;
  final List<AquascapeObject> objects;
  final DateTime? updatedAt;

  factory AquascapeLayoutResponse.fromJson(Map<String, dynamic> j) =>
      AquascapeLayoutResponse(
        deviceId: str0(j['device_id']),
        objects: mapList(j['objects']).map(AquascapeObject.fromJson).toList(),
        updatedAt: dt(j['updated_at']),
      );
}

/// Metadata 23 item dekorasi air tawar — 1:1 dengan `aquascape-catalog.js` &
/// `aquascape_studio.rs` di web.
class AquascapeCatalogItem {
  const AquascapeCatalogItem({
    required this.objectType,
    required this.category,
    required this.label,
    required this.defaultLayer,
    required this.defaultY,
    required this.rx,
    required this.ry,
    required this.solid,
  });

  final String objectType;
  final String category;
  final String label;
  final String defaultLayer;
  final double defaultY;
  final double rx;
  final double ry;
  final bool solid;
}

const kAquascapeCategories = <(String, String)>[
  ('rocks', 'Batu'),
  ('coral', 'Ornamen Karang'),
  ('driftwood', 'Kayu'),
  ('plants', 'Tanaman'),
  ('decorations', 'Dekorasi'),
];

const kAquascapeCatalog = <AquascapeCatalogItem>[
  // A. Batu
  AquascapeCatalogItem(objectType: 'small_stone', category: 'rocks', label: 'Batu Sungai Kecil', defaultLayer: 'foreground', defaultY: 0.88, rx: 30, ry: 18, solid: true),
  AquascapeCatalogItem(objectType: 'medium_rock', category: 'rocks', label: 'Batu Aquascape', defaultLayer: 'midground', defaultY: 0.82, rx: 56, ry: 38, solid: true),
  AquascapeCatalogItem(objectType: 'large_rock', category: 'rocks', label: 'Batu Dekoratif Besar', defaultLayer: 'midground', defaultY: 0.81, rx: 82, ry: 56, solid: true),
  AquascapeCatalogItem(objectType: 'seiryu_rock', category: 'rocks', label: 'Batu Seiryu', defaultLayer: 'midground', defaultY: 0.82, rx: 68, ry: 48, solid: true),
  AquascapeCatalogItem(objectType: 'lava_rock', category: 'rocks', label: 'Batu Lava Vulkanik', defaultLayer: 'midground', defaultY: 0.82, rx: 64, ry: 46, solid: true),
  AquascapeCatalogItem(objectType: 'rock_cluster', category: 'rocks', label: 'Gugusan Batu', defaultLayer: 'midground', defaultY: 0.82, rx: 86, ry: 52, solid: true),
  // B. Ornamen Karang (Dekoratif Air Tawar)
  AquascapeCatalogItem(objectType: 'branching_coral_ornament', category: 'coral', label: 'Karang Bercabang', defaultLayer: 'midground', defaultY: 0.78, rx: 56, ry: 54, solid: true),
  AquascapeCatalogItem(objectType: 'rounded_coral_ornament', category: 'coral', label: 'Karang Bulat', defaultLayer: 'midground', defaultY: 0.82, rx: 48, ry: 38, solid: true),
  AquascapeCatalogItem(objectType: 'reef_arch_ornament', category: 'coral', label: 'Lengkungan Karang', defaultLayer: 'midground', defaultY: 0.81, rx: 74, ry: 52, solid: true),
  AquascapeCatalogItem(objectType: 'fan_ornament', category: 'coral', label: 'Ornamen Kipas Air', defaultLayer: 'background', defaultY: 0.83, rx: 46, ry: 54, solid: false),
  // C. Kayu
  AquascapeCatalogItem(objectType: 'spider_wood', category: 'driftwood', label: 'Kayu Spider Wood', defaultLayer: 'midground', defaultY: 0.72, rx: 105, ry: 72, solid: true),
  AquascapeCatalogItem(objectType: 'branching_wood', category: 'driftwood', label: 'Kayu Bercabang', defaultLayer: 'midground', defaultY: 0.75, rx: 84, ry: 68, solid: true),
  AquascapeCatalogItem(objectType: 'curved_wood', category: 'driftwood', label: 'Kayu Melengkung', defaultLayer: 'midground', defaultY: 0.80, rx: 82, ry: 40, solid: true),
  AquascapeCatalogItem(objectType: 'small_roots', category: 'driftwood', label: 'Akar Kayu Kecil', defaultLayer: 'foreground', defaultY: 0.87, rx: 52, ry: 30, solid: false),
  // D. Tanaman
  AquascapeCatalogItem(objectType: 'anubias', category: 'plants', label: 'Anubias', defaultLayer: 'midground', defaultY: 0.77, rx: 50, ry: 40, solid: false),
  AquascapeCatalogItem(objectType: 'java_fern', category: 'plants', label: 'Java Fern', defaultLayer: 'background', defaultY: 0.83, rx: 52, ry: 68, solid: false),
  AquascapeCatalogItem(objectType: 'aquarium_moss', category: 'plants', label: 'Lumut Akuarium', defaultLayer: 'foreground', defaultY: 0.87, rx: 52, ry: 22, solid: false),
  AquascapeCatalogItem(objectType: 'vallisneria', category: 'plants', label: 'Vallisneria', defaultLayer: 'background', defaultY: 0.85, rx: 54, ry: 115, solid: false),
  AquascapeCatalogItem(objectType: 'cryptocoryne', category: 'plants', label: 'Cryptocoryne', defaultLayer: 'midground', defaultY: 0.81, rx: 48, ry: 46, solid: false),
  AquascapeCatalogItem(objectType: 'hairgrass', category: 'plants', label: 'Rumput Depan', defaultLayer: 'foreground', defaultY: 0.89, rx: 46, ry: 26, solid: false),
  // E. Dekorasi
  AquascapeCatalogItem(objectType: 'stone_cave', category: 'decorations', label: 'Gua Batu Mini', defaultLayer: 'midground', defaultY: 0.82, rx: 70, ry: 46, solid: true),
  AquascapeCatalogItem(objectType: 'wood_shelter', category: 'decorations', label: 'Lorong Kayu Alami', defaultLayer: 'midground', defaultY: 0.83, rx: 74, ry: 36, solid: true),
  AquascapeCatalogItem(objectType: 'pebble_path', category: 'decorations', label: 'Hamparan Kerikil', defaultLayer: 'foreground', defaultY: 0.90, rx: 72, ry: 20, solid: false),
];

AquascapeCatalogItem catalogMetaOf(String objectType) {
  for (final item in kAquascapeCatalog) {
    if (item.objectType == objectType) return item;
  }
  return kAquascapeCatalog[1];
}

String layerLabelId(String layer) => switch (layer) {
  'background' => 'Belakang',
  'foreground' => 'Depan',
  _ => 'Tengah',
};

String nextLayerOf(String layer) => switch (layer) {
  'background' => 'midground',
  'midground' => 'foreground',
  _ => 'background',
};

/// Tata letak default ADA freshwater 13 objek — sama persis dengan seed database & web.
const kDefaultAquascapeObjects = <AquascapeObject>[
  AquascapeObject(id: 'aq-val-left', objectType: 'vallisneria', category: 'plants', x: 0.13, y: 0.85, scale: 1.05, rotation: 0, layer: 'background', flipX: false),
  AquascapeObject(id: 'aq-rotala-left', objectType: 'java_fern', category: 'plants', x: 0.29, y: 0.82, scale: 0.92, rotation: -4, layer: 'background', flipX: false),
  AquascapeObject(id: 'aq-val-right', objectType: 'vallisneria', category: 'plants', x: 0.86, y: 0.86, scale: 1.0, rotation: 0, layer: 'background', flipX: true),
  AquascapeObject(id: 'aq-fern-right', objectType: 'java_fern', category: 'plants', x: 0.72, y: 0.82, scale: 0.95, rotation: 5, layer: 'background', flipX: true),
  AquascapeObject(id: 'aq-wood-main', objectType: 'spider_wood', category: 'driftwood', x: 0.30, y: 0.72, scale: 1.12, rotation: 0, layer: 'midground', flipX: false),
  AquascapeObject(id: 'aq-seiryu-left', objectType: 'rock_cluster', category: 'rocks', x: 0.22, y: 0.82, scale: 1.08, rotation: 0, layer: 'midground', flipX: false),
  AquascapeObject(id: 'aq-seiryu-right', objectType: 'seiryu_rock', category: 'rocks', x: 0.81, y: 0.82, scale: 0.96, rotation: 4, layer: 'midground', flipX: false),
  AquascapeObject(id: 'aq-anubias-left', objectType: 'anubias', category: 'plants', x: 0.25, y: 0.74, scale: 1.0, rotation: -6, layer: 'midground', flipX: false),
  AquascapeObject(id: 'aq-anubias-right', objectType: 'anubias', category: 'plants', x: 0.78, y: 0.77, scale: 0.88, rotation: 8, layer: 'midground', flipX: true),
  AquascapeObject(id: 'aq-grass-left', objectType: 'hairgrass', category: 'plants', x: 0.14, y: 0.89, scale: 1.0, rotation: 0, layer: 'foreground', flipX: false),
  AquascapeObject(id: 'aq-grass-mid', objectType: 'hairgrass', category: 'plants', x: 0.35, y: 0.89, scale: 0.9, rotation: 0, layer: 'foreground', flipX: false),
  AquascapeObject(id: 'aq-grass-right', objectType: 'hairgrass', category: 'plants', x: 0.73, y: 0.89, scale: 0.95, rotation: 0, layer: 'foreground', flipX: true),
  AquascapeObject(id: 'aq-pebbles-center', objectType: 'pebble_path', category: 'decorations', x: 0.52, y: 0.90, scale: 1.0, rotation: 0, layer: 'foreground', flipX: false),
];
