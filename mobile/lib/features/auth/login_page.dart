import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';
import '../../shared/widgets/app_background.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../shell/app_shell.dart';

/// Layar masuk — Fase 2 akan menyambungkan ke POST /api/auth/login
/// dan POST /api/auth/demo; untuk sekarang tombol langsung masuk shell
/// agar alur navigasi bisa diuji.
class LoginPage extends StatefulWidget {
  const LoginPage({super.key});

  @override
  State<LoginPage> createState() => _LoginPageState();
}

class _LoginPageState extends State<LoginPage> {
  final _usernameController = TextEditingController();
  final _passwordController = TextEditingController();
  bool _obscure = true;

  @override
  void dispose() {
    _usernameController.dispose();
    _passwordController.dispose();
    super.dispose();
  }

  void _enterApp() {
    Navigator.of(context).pushReplacement(
      MaterialPageRoute<void>(builder: (_) => const AppShell()),
    );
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
                          const SizedBox(height: 20),
                          AppButton(
                            label: 'Masuk',
                            variant: AppButtonVariant.primary,
                            expand: true,
                            onPressed: _enterApp,
                          ),
                          const SizedBox(height: 8),
                          AppButton(
                            label: 'Masuk Cepat (Mode Demo)',
                            variant: AppButtonVariant.ghost,
                            expand: true,
                            onPressed: _enterApp,
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 16),
                    Text(
                      'Fase 2: autentikasi menyambung ke backend',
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
