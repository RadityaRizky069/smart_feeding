import 'json.dart';

/// `SystemSettings` — GET/PUT /api/settings (lengkap 1:1 dengan shared/src/models.rs).
class SystemSettings {
  const SystemSettings({
    required this.aquariumName,
    required this.aquariumDescription,
    required this.fishCount,
    required this.timezone,
    required this.dateFormat,
    required this.tempMin,
    required this.tempMax,
    required this.phMin,
    required this.phMax,
    required this.waterLevelMin,
    required this.waterLevelMax,
    required this.defaultFeedingPortion,
    required this.defaultFeedingGrams,
    required this.maxFeedingsPerDay,
    required this.feedingCooldownSecs,
    required this.waterTargetLevel,
    required this.waterChangePercent,
    required this.waterSafetyMin,
    required this.waterSafetyMax,
    required this.waterMaxDurationSecs,
    required this.autoFeedingEnabled,
    required this.autoWaterChangeEnabled,
    required this.theme,
    required this.reduceMotion,
    required this.updatedAt,
  });

  final String aquariumName;
  final String aquariumDescription;
  final int fishCount;
  final String timezone;
  final String dateFormat;
  final double tempMin;
  final double tempMax;
  final double phMin;
  final double phMax;
  final double waterLevelMin;
  final double waterLevelMax;
  final String defaultFeedingPortion;
  final double defaultFeedingGrams;
  final int maxFeedingsPerDay;
  final int feedingCooldownSecs;
  final double waterTargetLevel;
  final double waterChangePercent;
  final double waterSafetyMin;
  final double waterSafetyMax;
  final int waterMaxDurationSecs;
  final bool autoFeedingEnabled;
  final bool autoWaterChangeEnabled;
  final String theme;
  final bool reduceMotion;
  final DateTime? updatedAt;

  SystemSettings copyWith({
    String? aquariumName,
    String? aquariumDescription,
    int? fishCount,
    String? timezone,
    String? dateFormat,
    double? tempMin,
    double? tempMax,
    double? phMin,
    double? phMax,
    double? waterLevelMin,
    double? waterLevelMax,
    String? defaultFeedingPortion,
    double? defaultFeedingGrams,
    int? maxFeedingsPerDay,
    int? feedingCooldownSecs,
    double? waterTargetLevel,
    double? waterChangePercent,
    double? waterSafetyMin,
    double? waterSafetyMax,
    int? waterMaxDurationSecs,
    bool? autoFeedingEnabled,
    bool? autoWaterChangeEnabled,
    String? theme,
    bool? reduceMotion,
    DateTime? updatedAt,
  }) => SystemSettings(
    aquariumName: aquariumName ?? this.aquariumName,
    aquariumDescription: aquariumDescription ?? this.aquariumDescription,
    fishCount: fishCount ?? this.fishCount,
    timezone: timezone ?? this.timezone,
    dateFormat: dateFormat ?? this.dateFormat,
    tempMin: tempMin ?? this.tempMin,
    tempMax: tempMax ?? this.tempMax,
    phMin: phMin ?? this.phMin,
    phMax: phMax ?? this.phMax,
    waterLevelMin: waterLevelMin ?? this.waterLevelMin,
    waterLevelMax: waterLevelMax ?? this.waterLevelMax,
    defaultFeedingPortion: defaultFeedingPortion ?? this.defaultFeedingPortion,
    defaultFeedingGrams: defaultFeedingGrams ?? this.defaultFeedingGrams,
    maxFeedingsPerDay: maxFeedingsPerDay ?? this.maxFeedingsPerDay,
    feedingCooldownSecs: feedingCooldownSecs ?? this.feedingCooldownSecs,
    waterTargetLevel: waterTargetLevel ?? this.waterTargetLevel,
    waterChangePercent: waterChangePercent ?? this.waterChangePercent,
    waterSafetyMin: waterSafetyMin ?? this.waterSafetyMin,
    waterSafetyMax: waterSafetyMax ?? this.waterSafetyMax,
    waterMaxDurationSecs: waterMaxDurationSecs ?? this.waterMaxDurationSecs,
    autoFeedingEnabled: autoFeedingEnabled ?? this.autoFeedingEnabled,
    autoWaterChangeEnabled:
        autoWaterChangeEnabled ?? this.autoWaterChangeEnabled,
    theme: theme ?? this.theme,
    reduceMotion: reduceMotion ?? this.reduceMotion,
    updatedAt: updatedAt ?? this.updatedAt,
  );

  Map<String, dynamic> toUpdateJson() => {
    'aquarium_name': aquariumName,
    'aquarium_description': aquariumDescription,
    'fish_count': fishCount,
    'timezone': timezone,
    'date_format': dateFormat,
    'temp_min': tempMin,
    'temp_max': tempMax,
    'ph_min': phMin,
    'ph_max': phMax,
    'water_level_min': waterLevelMin,
    'water_level_max': waterLevelMax,
    'default_feeding_portion': defaultFeedingPortion,
    'default_feeding_grams': defaultFeedingGrams,
    'max_feedings_per_day': maxFeedingsPerDay,
    'feeding_cooldown_secs': feedingCooldownSecs,
    'water_target_level': waterTargetLevel,
    'water_change_percent': waterChangePercent,
    'water_safety_min': waterSafetyMin,
    'water_safety_max': waterSafetyMax,
    'water_max_duration_secs': waterMaxDurationSecs,
    'auto_feeding_enabled': autoFeedingEnabled,
    'auto_water_change_enabled': autoWaterChangeEnabled,
    'theme': theme,
    'reduce_motion': reduceMotion,
  };

  factory SystemSettings.fromJson(Map<String, dynamic> j) => SystemSettings(
    aquariumName: str0(j['aquarium_name'], 'AquaSense Reef Studio'),
    aquariumDescription: str0(j['aquarium_description']),
    fishCount: int0(j['fish_count'], 6),
    timezone: str0(j['timezone'], 'Asia/Jakarta'),
    dateFormat: str0(j['date_format'], 'DD/MM/YYYY HH:mm'),
    tempMin: dbl0(j['temp_min'], 25.0),
    tempMax: dbl0(j['temp_max'], 29.0),
    phMin: dbl0(j['ph_min'], 6.5),
    phMax: dbl0(j['ph_max'], 7.8),
    waterLevelMin: dbl0(j['water_level_min'], 70.0),
    waterLevelMax: dbl0(j['water_level_max'], 95.0),
    defaultFeedingPortion: str0(j['default_feeding_portion'], 'sedang'),
    defaultFeedingGrams: dbl0(j['default_feeding_grams'], 3.5),
    maxFeedingsPerDay: int0(j['max_feedings_per_day'], 6),
    feedingCooldownSecs: int0(j['feeding_cooldown_secs'], 120),
    waterTargetLevel: dbl0(j['water_target_level'], 88.0),
    waterChangePercent: dbl0(j['water_change_percent'], 20.0),
    waterSafetyMin: dbl0(j['water_safety_min'], 45.0),
    waterSafetyMax: dbl0(j['water_safety_max'], 95.0),
    waterMaxDurationSecs: int0(j['water_max_duration_secs'], 300),
    autoFeedingEnabled: bool0(j['auto_feeding_enabled']),
    autoWaterChangeEnabled: bool0(j['auto_water_change_enabled']),
    theme: str0(j['theme'], 'dark'),
    reduceMotion: bool0(j['reduce_motion']),
    updatedAt: dt(j['updated_at']),
  );
}
