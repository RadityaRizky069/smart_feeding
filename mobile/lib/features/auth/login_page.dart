import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';
import '../../shared/widgets/app_background.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import 'auth_controller.dart';

/// Layar masuk — menyambung ke POST /api/auth/login dan
/// POST /api/auth/demo. RootGate otomatis berpindah ke shell
/// setelah authStatusProvider berhasil.
class LoginPage extends ConsumerStatefulWidget {
  const LoginPage({super.key});

  @override
  ConsumerState<LoginPage> createState() => _LoginPageState();
}

class _LoginPageState extends ConsumerState<LoginPage> {
  final _usernameController = TextEditingController();
  final _passwordController = TextEditingController();
  bool _obscure = true;
  bool _loading = false;
  String? _error;

  @override
  void dispose() {
    _usernameController.dispose();
    _passwordController.dispose();
    super.dispose();
  }

  Future<void> _run(Future<String?> Function() action) async {
    if (_loading) return;
    setState(() {
      _loading = true;
      _error = null;
    });
    final error = await action();
    if (!mounted) return;
    setState(() {
      _loading = false;
      _error = error;
    });
  }

  void _signIn() {
    _run(
      () => ref
          .read(authControllerProvider)
          .signIn(_usernameController.text.trim(), _passwordController.text),
    );
  }

  void _signInDemo() {
    _run(() => ref.read(authControllerProvider).signInDemo());
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return Scaffold(
      body: AppBackground(
        child: SafeArea(
          child: Center(
            child: SingleChildScrollView(
              padding: const EdgeInsets.symmetric(horizontal: 24),
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 420),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    // ── Identitas ──
                    const Icon(
                      Icons.water_rounded,
                      size: 44,
                      color: AppTokens.aqua,
                    ),
                    const SizedBox(height: 12),
                    Text(
                      'AquaSense',
                      textAlign: TextAlign.center,
                      style: theme.textTheme.headlineSmall,
                    ),
                    const SizedBox(height: 6),
                    Text(
                      'Monitoring & kontrol smart aquarium',
                      textAlign: TextAlign.center,
                      style: theme.textTheme.bodySmall,
                    ),
                    const SizedBox(height: 28),

                    // ── Form ──
                    GlassCard(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          Text('Masuk', style: theme.textTheme.titleLarge),
                          const SizedBox(height: 18),
                          TextField(
                            controller: _usernameController,
                            autofillHints: const [AutofillHints.username],
                            decoration: const InputDecoration(
                              labelText: 'Nama pengguna',
                              hintText: 'admin',
                            ),
                          ),
                          const SizedBox(height: 12),
                          TextField(
                            controller: _passwordController,
                            obscureText: _obscure,
                            autofillHints: const [AutofillHints.password],
                            onSubmitted: (_) => _signIn(),
                            decoration: InputDecoration(
                              labelText: 'Kata sandi',
                              suffixIcon: IconButton(
                                icon: Icon(
                                  _obscure
                                      ? Icons.visibility_outlined
                                      : Icons.visibility_off_outlined,
                                  size: 20,
                                ),
                                onPressed: () =>
                                    setState(() => _obscure = !_obscure),
                              ),
                            ),
                          ),
                          if (_error != null) ...[
                            const SizedBox(height: 12),
                            Text(
                              _error!,
                              style: theme.textTheme.bodySmall?.copyWith(
                                color: theme.colorScheme.error,
                              ),
                            ),
                          ],
                          const SizedBox(height: 20),
                          AppButton(
                            label: _loading ? 'Memproses…' : 'Masuk',
                            variant: AppButtonVariant.primary,
                            expand: true,
                            onPressed: _loading ? null : _signIn,
                          ),
                          const SizedBox(height: 8),
                          AppButton(
                            label: 'Masuk Cepat (Mode Demo)',
                            variant: AppButtonVariant.ghost,
                            expand: true,
                            onPressed: _loading ? null : _signInDemo,
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 16),
                    Text(
                      'Belum punya akun? Gunakan Mode Demo',
                      textAlign: TextAlign.center,
                      style: theme.textTheme.labelSmall,
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
