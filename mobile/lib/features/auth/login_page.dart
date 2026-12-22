import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/config/app_config.dart';
import '../../core/storage/session_store.dart';
import '../../shared/widgets/app_background.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/brand_logo.dart';
import '../../shared/widgets/glass_card.dart';
import 'auth_controller.dart';

/// Layar masuk AquaSense — selaras 1:1 dengan gaya Liquid Glass Web V6/V7.
class LoginPage extends ConsumerStatefulWidget {
  const LoginPage({super.key, this.connectionError, this.onRetry});

  /// Pesan kegagalan koneksi dari RootGate (mis. backend belum berjalan).
  final String? connectionError;
  final VoidCallback? onRetry;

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

  Future<void> _editServerUrl() async {
    final current = ref.read(baseUrlProvider);
    final ctrl = TextEditingController(text: current);
    String? err;

    final nextUrl = await showDialog<String>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setModalState) {
          void submit() {
            final raw = ctrl.text.trim().replaceAll(RegExp(r'/+$'), '');
            final uri = Uri.tryParse(raw);
            if (uri == null ||
                !(uri.isScheme('http') || uri.isScheme('https')) ||
                uri.host.isEmpty) {
              setModalState(
                () => err = 'URL tidak valid — awali http:// atau https://',
              );
              return;
            }
            Navigator.of(ctx).pop(raw);
          }

          return Dialog(
            backgroundColor: Colors.transparent,
            child: GlassCard(
              variant: GlassVariant.smoke,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Text(
                    'Alamat Server Backend',
                    style: Theme.of(ctx).textTheme.titleLarge,
                  ),
                  const SizedBox(height: 6),
                  Text(
                    'Emulator: http://10.0.2.2:8081 • HP Fisik: http://<IP-PC>:8081',
                    style: Theme.of(ctx).textTheme.bodySmall,
                  ),
                  const SizedBox(height: 14),
                  TextField(
                    controller: ctrl,
                    keyboardType: TextInputType.url,
                    decoration: const InputDecoration(
                      labelText: 'Base URL',
                      hintText: 'http://10.0.2.2:8081',
                    ),
                  ),
                  if (err != null) ...[
                    const SizedBox(height: 8),
                    Text(
                      err!,
                      style: Theme.of(ctx).textTheme.bodySmall
                          ?.copyWith(color: Theme.of(ctx).colorScheme.error),
                    ),
                  ],
                  const SizedBox(height: 18),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.end,
                    children: [
                      AppButton(
                        label: 'Batal',
                        variant: AppButtonVariant.ghost,
                        small: true,
                        onPressed: () => Navigator.of(ctx).pop(),
                      ),
                      const SizedBox(width: 8),
                      AppButton(
                        label: 'Simpan',
                        variant: AppButtonVariant.primary,
                        small: true,
                        onPressed: submit,
                      ),
                    ],
                  ),
                ],
              ),
            ),
          );
        },
      ),
    );
    ctrl.dispose();
    if (nextUrl != null && nextUrl != current) {
      await ref.read(sessionStoreProvider).saveBaseUrl(nextUrl);
      ref.read(baseUrlProvider.notifier).state = nextUrl;
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final baseUrl = ref.watch(baseUrlProvider);

    return Scaffold(
      body: AppBackground(
        child: SafeArea(
          child: Center(
            child: SingleChildScrollView(
              padding: const EdgeInsets.symmetric(horizontal: 22, vertical: 24),
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 420),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  children: [
                    if (widget.connectionError != null) ...[
                      Container(
                        padding: const EdgeInsets.all(14),
                        decoration: BoxDecoration(
                          color: theme.colorScheme.error.withValues(
                            alpha: 0.10,
                          ),
                          borderRadius: BorderRadius.circular(16),
                          border: Border.all(
                            color: theme.colorScheme.error.withValues(
                              alpha: 0.35,
                            ),
                          ),
                        ),
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Row(
                              children: [
                                Icon(
                                  Icons.cloud_off_outlined,
                                  size: 18,
                                  color: theme.colorScheme.error,
                                ),
                                const SizedBox(width: 8),
                                Expanded(
                                  child: Text(
                                    'Koneksi ke server gagal',
                                    style: theme.textTheme.titleSmall?.copyWith(
                                      color: theme.colorScheme.error,
                                    ),
                                  ),
                                ),
                              ],
                            ),
                            const SizedBox(height: 6),
                            Text(
                              widget.connectionError!,
                              style: theme.textTheme.bodySmall,
                            ),
                            if (widget.onRetry != null) ...[
                              const SizedBox(height: 10),
                              Align(
                                alignment: Alignment.centerRight,
                                child: AppButton(
                                  label: 'Coba Lagi',
                                  variant: AppButtonVariant.normal,
                                  small: true,
                                  onPressed: widget.onRetry,
                                ),
                              ),
                            ],
                          ],
                        ),
                      ),
                      const SizedBox(height: 14),
                    ],
                    Center(
                      child: Container(
                        width: 60,
                        height: 60,
                        decoration: BoxDecoration(
                          shape: BoxShape.circle,
                          color: isDark
                              ? const Color(0x1CFFFFFF)
                              : const Color(0x88FFFFFF),
                          border: Border.all(
                            color: isDark
                                ? const Color(0x38FFFFFF)
                                : const Color(0xCCFFFFFF),
                          ),
                          boxShadow: [
                            BoxShadow(
                              color: Colors.black.withValues(alpha: 0.18),
                              blurRadius: 24,
                              offset: const Offset(0, 8),
                            ),
                          ],
                        ),
                        child: const Center(child: BrandLogo(size: 30)),
                      ),
                    ),
                    const SizedBox(height: 14),
                    Text(
                      'AquaSense',
                      textAlign: TextAlign.center,
                      style: theme.textTheme.headlineSmall,
                    ),
                    const SizedBox(height: 4),
                    Text(
                      'Smart Aquarium, Smarter Living.',
                      textAlign: TextAlign.center,
                      style: theme.textTheme.bodySmall,
                    ),
                    const SizedBox(height: 28),

                    // Kartu Login Liquid Glass Netral
                    GlassCard(
                      variant: GlassVariant.smoke,
                      padding: const EdgeInsets.all(24),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          Text(
                            'Autentikasi AquaSense',
                            style: theme.textTheme.titleLarge,
                          ),
                          const SizedBox(height: 4),
                          Text(
                            'Masuk untuk memantau & mengontrol perangkat akuarium Anda.',
                            style: theme.textTheme.bodySmall,
                          ),
                          const SizedBox(height: 20),
                          TextField(
                            controller: _usernameController,
                            autofillHints: const [AutofillHints.username],
                            decoration: const InputDecoration(
                              labelText: 'Username',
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
                              labelText: 'Kata Sandi',
                              suffixIcon: IconButton(
                                icon: Icon(
                                  _obscure
                                      ? Icons.visibility_outlined
                                      : Icons.visibility_off_outlined,
                                  size: 19,
                                  color: theme.colorScheme.onSurfaceVariant,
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
                          const SizedBox(height: 10),
                          AppButton(
                            label: 'Masuk Cepat (Mode Demo)',
                            variant: AppButtonVariant.normal,
                            expand: true,
                            onPressed: _loading ? null : _signInDemo,
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 16),
                    Center(
                      child: GestureDetector(
                        onTap: _editServerUrl,
                        child: Container(
                          padding: const EdgeInsets.symmetric(
                            horizontal: 14,
                            vertical: 7,
                          ),
                          decoration: BoxDecoration(
                            color: isDark
                                ? const Color(0x0DFFFFFF)
                                : const Color(0x55FFFFFF),
                            borderRadius: BorderRadius.circular(999),
                            border: Border.all(
                              color: isDark
                                  ? const Color(0x1CFFFFFF)
                                  : const Color(0x20121418),
                            ),
                          ),
                          child: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Icon(
                                Icons.dns_outlined,
                                size: 14,
                                color: theme.colorScheme.onSurfaceVariant,
                              ),
                              const SizedBox(width: 6),
                              Text(baseUrl, style: theme.textTheme.labelSmall),
                              const SizedBox(width: 6),
                              Icon(
                                Icons.edit_outlined,
                                size: 12,
                                color: theme.colorScheme.onSurfaceVariant,
                              ),
                            ],
                          ),
                        ),
                      ),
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
