import 'json.dart';

/// `UserProfile` — profil pengguna aktif.
class UserProfile {
  const UserProfile({
    required this.id,
    required this.username,
    required this.displayName,
    required this.email,
    required this.role,
  });

  final String id;
  final String username;
  final String displayName;
  final String email;
  final String role;

  factory UserProfile.fromJson(Map<String, dynamic> j) => UserProfile(
    id: str0(j['id']),
    username: str0(j['username']),
    displayName: str0(j['display_name']),
    email: str0(j['email']),
    role: str0(j['role']),
  );
}

/// `LoginResponse` — hasil POST /api/auth/login & /api/auth/demo.
class LoginResponse {
  const LoginResponse({
    required this.token,
    required this.expiresAt,
    required this.user,
  });

  final String token;
  final DateTime? expiresAt;
  final UserProfile user;

  factory LoginResponse.fromJson(Map<String, dynamic> j) => LoginResponse(
    token: str0(j['token']),
    expiresAt: dt(j['expires_at']),
    user: UserProfile.fromJson(
      (j['user'] as Map?)?.cast<String, dynamic>() ?? const {},
    ),
  );
}

/// `AuthStatusResponse` — GET /api/auth/status.
class AuthStatus {
  const AuthStatus({
    required this.authenticated,
    required this.demoAuthEnabled,
    this.user,
  });

  final bool authenticated;
  final bool demoAuthEnabled;
  final UserProfile? user;

  factory AuthStatus.fromJson(Map<String, dynamic> j) => AuthStatus(
    authenticated: bool0(j['authenticated']),
    demoAuthEnabled: bool0(j['demo_auth_enabled']),
    user: j['user'] is Map
        ? UserProfile.fromJson((j['user'] as Map).cast<String, dynamic>())
        : null,
  );
}
