# Starter kit React (phase 1) — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal :** transformer l'application Laravel for Rust de base en équivalent du starter kit React officiel de Laravel (auth, vérification d'email, dashboard, paramètres), sans 2FA ni passkeys.

**Architecture :** côté front, on porte les fichiers de `laravel/react-starter-kit` à un commit figé, avec un `resources/js/routes.ts` à la place de Wayfinder. Côté serveur, des handlers par ressource s'appuient directement sur `laravel::auth` (`Auth`, `Passwords`, `EmailVerification`). Chaque parcours a ses tests de feature HTTP.

**Tech Stack :** Rust `laravel-rust 0.1.5`, Inertia v3, React 19, Tailwind 4, shadcn/ui (Radix), Vite Plus.

**Spec :** `docs/superpowers/specs/2026-12-04-starter-kit-design.md`

## Global Constraints

- Kit source : `laravel/react-starter-kit` au commit `5610461b527634fe68793ed6921b3473b38d9d5c`. Lecture : `gh api "repos/laravel/react-starter-kit/contents/<path>?ref=5610461b527634fe68793ed6921b3473b38d9d5c" --jq .content | base64 -d`.
- Retirer tout ce qui relève des blocs `@chisel-2fa` et `@chisel-passkeys`. Garder le contenu des autres blocs `@chisel-*` (registration, email-verification, password-confirmation) et supprimer les marqueurs.
- Ne pas porter : `manage-two-factor.tsx`, `two-factor-*.tsx`, `passkey-*.tsx`, `manage-passkeys.tsx`, `use-two-factor-auth.ts`, `ui/input-otp.tsx`, `pages/auth/two-factor-challenge.tsx`, `pages/welcome.tsx`, et les dépendances `@laravel/passkeys` et `input-otp`.
- Remplacer chaque import Wayfinder (`@/routes…`, `@/actions/…`) par `resources/js/routes.ts`. Les formulaires `<Form {...x.form()}>` deviennent `<Form action={routes.x} method="post">` (ou `patch`/`put`/`delete`, selon la route).
- Interface en anglais : textes du kit tels quels, messages Rust compris.
- Noms des composants Inertia = chemins du kit : `auth/login`, `auth/register`, `auth/forgot-password`, `auth/reset-password`, `auth/verify-email`, `auth/confirm-password`, `dashboard`, `settings/profile`, `settings/security`, `settings/appearance`. `Welcome` et `Error` ne changent pas.
- Avant d'utiliser une API du framework, lire sa doc : `bash .agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`, puis `authentication.md`, `passwords.md`, `verification.md`, `rate-limiting.md`, `inertia.md`, `middleware.md`, `session.md`, `cookies.md`, `testing.md`. Charger les skills `.agents/skills/` concernés (auth, testing, inertia-frontend, validation).
- Branche `feat/starter-kit`, PR vers `main` (squash) avec un titre Conventional Commits. Ne pas toucher à la version ni au changelog.
- Chaque tâche se termine par une suite verte : `cargo test`, `cargo clippy --all-targets -- -D warnings`, et pour toute tâche qui touche au front, `npm run types:check && npm run check && npm run build`.

## Review Focus

1. **Email en majuscules** à l'inscription ou à la connexion (`Taylor@Example.com`) : il doit être normalisé (`#[transform(lowercase)]`), puis retrouvé et refusé comme doublon. → tests dans la Tâche 4 et la Tâche 3.
2. **Changement d'email vers un email déjà pris** : erreur de validation sur `email`, pas d'erreur 500 sur la contrainte unique. → test dans la Tâche 8.
3. **Fuite du hash dans les props** : `auth.user.password` et `auth.user.remember_token` ne doivent jamais apparaître dans les props. → test dans la Tâche 2.
4. **Accès direct à `/settings/security` sans confirmation récente** : redirection vers `/user/confirm-password`, puis retour à la page demandée après confirmation. → test dans la Tâche 7.
5. **Suppression du compte avec un mauvais mot de passe** : le compte n'est pas supprimé, une erreur s'affiche sur `password` et l'utilisateur reste connecté. → test dans la Tâche 8.

---

### Task 1 : socle front (outillage, shadcn, layouts, routes.ts)

**Files :**
- Modify : `vite.config.ts`, `package.json` (+ `package-lock.json`), `tsconfig.json` (alias `@/*` → `resources/js/*` s'il manque), `resources/css/app.css`, `resources/js/app.tsx`
- Create (portés du kit) : `resources/js/components/**` (hors exclusions), `resources/js/components/ui/**`, `resources/js/hooks/**`, `resources/js/layouts/**`, `resources/js/lib/utils.ts`, `resources/js/types/**`
- Create : `resources/js/routes.ts`
- Reformat : `resources/js/pages/Welcome.tsx`, `resources/js/pages/Error.tsx`, `resources/js/welcome/terrain.ts`

**Interfaces :**
- Produces : `resources/js/routes.ts`, un objet d'URLs constant :

```ts
export const routes = {
    home: '/',
    dashboard: '/dashboard',
    login: '/login',
    logout: '/logout',
    register: '/register',
    password: { request: '/forgot-password', email: '/forgot-password', reset: '/reset-password' },
    verification: { notice: '/verify-email', send: '/email/verification-notification' },
    confirmPassword: '/user/confirm-password',
    profile: '/settings/profile',
    security: '/settings/security',
    userPassword: '/settings/password',
    appearance: '/settings/appearance',
} as const;
```

- Produces : le type `Auth` / `User` (`resources/js/types/auth.ts`, sans `two_factor_enabled`), et les props partagées attendues par les layouts : `name: string`, `auth: { user: User | null }`, `sidebarOpen: boolean`.

- [ ] **Step 1 :** créer la branche : `git switch -c feat/starter-kit`.
- [ ] **Step 2 :** aligner `vite.config.ts` sur la section fmt/lint du kit (`printWidth: 80`, `sortTailwindcss`, ignore `resources/js/components/ui/*`), passer à `react({ compiler: true })` et ajouter `babel-plugin-react-compiler` en devDependency si le kit le fait. Garder `typeCheck` si `npm run check` passe avec.
- [ ] **Step 3 :** ajouter les dépendances du kit (Radix, `class-variance-authority`, `clsx`, `lucide-react`, `sonner`, `tailwind-merge`, `tw-animate-css`), sans `@laravel/passkeys` ni `input-otp`, puis `npm install`.
- [ ] **Step 4 :** porter `resources/css/app.css` du kit (tokens shadcn, dark mode) en gardant ce dont Welcome a besoin (polices Instrument). Porter `lib/`, `hooks/`, `types/`, `components/ui/`, `components/` et `layouts/` en appliquant les Global Constraints.
- [ ] **Step 5 :** réécrire `resources/js/app.tsx` d'après celui du kit : layout `null` pour `Welcome` et `Error`, `AuthLayout` pour `auth/*`, `[AppLayout, SettingsLayout]` pour `settings/*`, `AppLayout` sinon. Garder `serverHead: true` et le listener `laravel:restarted` existants.
- [ ] **Step 6 :** lancer `npm run check:fix && npm run types:check && npm run check && npm run build`. Résultat attendu : aucune erreur.
- [ ] **Step 7 :** lancer `cargo test`. Résultat attendu : PASS (les tests welcome et api inchangés).
- [ ] **Step 8 :** commit séparé pour `docs/superpowers/` (`docs: add starter kit design and plan`), puis commit `feat: port starter kit frontend foundation`.

### Task 2 : modèle User, props partagées, seeder

**Files :**
- Modify : `src/models/user.rs`, `src/http/middleware/handle_inertia_requests.rs`, `database/seeders/mod.rs`
- Test : `tests/shared_props.rs`

**Interfaces :**
- Produces : `User` dérive `MustVerifyEmail`, plus `impl From<&User> for Address`. Props partagées : `name`, `status`, `auth.user` (`User` sérialisé ou `null`), `sidebarOpen` (`true` sauf si le cookie `sidebar_state` vaut autre chose que `"true"`).

- [ ] **Step 1 : écrire les tests qui doivent échouer**

```rust
#[laravel::test]
async fn guests_share_a_null_user(app: Application) {
    app.get("/").await.assert_inertia().equals("auth.user", json!(null)).equals("sidebarOpen", true);
}

#[laravel::test]
async fn the_logged_in_user_is_shared_without_secrets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/").acting_as(&user).await.assert_inertia()
        .equals("auth.user.email", user.email.as_str())
        .missing("auth.user.password")
        .missing("auth.user.remember_token");
    Ok(())
}

#[laravel::test]
async fn a_closed_sidebar_cookie_is_shared(app: Application) {
    app.get("/").with_cookie("sidebar_state", "false").await.assert_inertia().equals("sidebarOpen", false);
}
```

(Pour l'API cookie des tests, se référer à `testing.md` si `with_cookie` porte un autre nom.)

- [ ] **Step 2 :** lancer `cargo test --test shared_props`. Résultat attendu : FAIL (`auth` absent).
- [ ] **Step 3 :** implémenter `share` (lire `request.user::<User>()` et `request.cookie("sidebar_state")`), le derive `MustVerifyEmail` et `From<&User> for Address`. Dans le seeder : créer `test@example.com` / `password`, nom `Test User`, email vérifié, via la factory.
- [ ] **Step 4 :** lancer `cargo test`. Résultat attendu : PASS.
- [ ] **Step 5 :** commit `feat: share auth user and sidebar state`.

### Task 3 : connexion, déconnexion, dashboard

**Files :**
- Create : `src/http/handlers/auth/mod.rs`, `src/http/handlers/auth/session.rs` (`create`, `store`, `destroy`), `src/http/handlers/dashboard.rs` (`show`), `resources/js/pages/auth/login.tsx`, `resources/js/pages/dashboard.tsx`
- Modify : `src/http/handlers/mod.rs`, `src/routes/web.rs`
- Test : `tests/auth/main.rs` + `tests/auth/login.rs` (ou `tests/auth_login.rs` à plat si `cargo test` ne découvre pas les sous-dossiers ; même convention pour les tâches suivantes)

**Interfaces :**
- Produces : `session::create` marqué `#[laravel::auth::page(login)]` et rendant `auth/login` avec les props `canResetPassword: true` et `status`. `dashboard::show` marqué `#[laravel::auth::page(home)]`. Routes : `GET|POST /login` (`RedirectIfAuthenticated`), `POST /logout` (`Authenticate`), `GET /dashboard` (`Authenticate` + `RequireVerifiedEmail`, ce dernier ajouté à la Tâche 6).
- Formulaire `Login { email (lowercase, required, email), password: Password, remember: bool }`. Throttle : clé `login:{email}|{ip}`, `Limit::per_minute(5)`, `hit` seulement en cas d'échec et `clear` en cas de succès (voir `authentication.md#throttling-login-attempts`).

- [ ] **Step 1 : écrire les tests qui doivent échouer.** `the_login_page_renders` (composant `auth/login`), `users_can_log_in` (redirection vers `/dashboard`, `assert_authenticated_as`), `emails_are_matched_case_insensitively` (POST avec `user.email.to_uppercase()` → authentifié), `users_cannot_log_in_with_a_wrong_password` (`assert_guest`, erreur sur `email`), `login_is_throttled_after_five_failures` (6e tentative en erreur, même avec le bon mot de passe), `users_can_log_out` (POST `/logout` → redirection `/`, `assert_guest`), `guests_are_redirected_from_the_dashboard` (→ `/login`), `logged_in_users_are_redirected_from_login` (→ `/dashboard`).
- [ ] **Step 2 :** lancer `cargo test --test auth`. Résultat attendu : FAIL.
- [ ] **Step 3 :** implémenter les handlers, les routes et les pages (`login.tsx` porté, `dashboard.tsx` porté). `destroy` appelle `auth.logout()` puis `inertia.clear_history()` et redirige vers `/`. Activer `encrypt_history(true)` dans `HandleInertiaRequests::configure`.
- [ ] **Step 4 :** lancer la suite complète, front compris. Résultat attendu : PASS.
- [ ] **Step 5 :** commit `feat: add login, logout and dashboard`.

### Task 4 : inscription

**Files :**
- Create : `src/http/handlers/auth/registration.rs` (`create`, `store`), `resources/js/pages/auth/register.tsx`
- Modify : `src/http/handlers/auth/mod.rs`, `src/routes/web.rs`, `resources/js/pages/auth/login.tsx` (lien Sign up)
- Test : `tests/auth/registration.rs`

**Interfaces :**
- Consumes : `dashboard::show` (Tâche 3).
- Produces : `GET|POST /register` (`RedirectIfAuthenticated`). Formulaire `Register { name (required, max_length(255)), email (lowercase, required, email, max_length(255), unique(User::email)), password: Password (required, password, confirmed) }`. Après la création : `auth.login`, `verification.send_link`, redirection vers `/dashboard`.

- [ ] **Step 1 : écrire les tests qui doivent échouer.** `the_registration_page_renders`, `new_users_can_register` (avec `mail::fake()` : authentifié, redirection `/dashboard`, un `VerificationEmail` en file), `registration_rejects_a_taken_email_in_any_case` (email existant passé en majuscules → erreur sur `email`, toujours un seul utilisateur), `registration_requires_a_confirmed_password`.
- [ ] **Step 2 :** lancer les tests. Résultat attendu : FAIL.
- [ ] **Step 3 :** implémenter.
- [ ] **Step 4 :** lancer la suite complète. Résultat attendu : PASS.
- [ ] **Step 5 :** commit `feat: add registration`.

### Task 5 : mot de passe oublié et réinitialisation

**Files :**
- Create : `src/http/handlers/auth/password_reset.rs` (`create`, `store`, `edit`, `update`), `resources/js/pages/auth/forgot-password.tsx`, `resources/js/pages/auth/reset-password.tsx`
- Modify : `src/http/handlers/auth/mod.rs`, `src/routes/web.rs`
- Test : `tests/auth/password_reset.rs`

**Interfaces :**
- Produces : `GET|POST /forgot-password`, `GET /reset-password/{token}` (`edit`, marqué `#[laravel::auth::page(reset_password)]`, props `token` et `email` venant de la query), `POST /reset-password` (`update`), le tout derrière `RedirectIfAuthenticated`. `POST /forgot-password` est limité par `Throttle::per_minute(6).bucket("password-reset")`.
- Messages, mot pour mot : `"A reset link will be sent if the account exists."` (status, identique que l'email existe ou non) et `"Your password has been reset."` (status, redirection vers `/login`).

- [ ] **Step 1 : écrire les tests qui doivent échouer.** `the_forgot_password_page_renders`, `a_reset_link_is_queued` (lire le `ResetPasswordEmail` en file), `unknown_emails_get_the_same_status` (aucun mail, même status flashé), `the_reset_page_renders_with_token_and_email` (props), `users_can_reset_their_password` (puis la connexion avec le nouveau mot de passe réussit), `an_invalid_token_is_rejected` (erreur sur `email`).
- [ ] **Step 2 :** lancer les tests. Résultat attendu : FAIL.
- [ ] **Step 3 :** implémenter (voir `passwords.md`). Ajouter un lien « Forgot password? » sur la page de connexion, déjà présent dans le kit.
- [ ] **Step 4 :** lancer la suite complète. Résultat attendu : PASS.
- [ ] **Step 5 :** commit `feat: add password reset`.

### Task 6 : vérification d'email

**Files :**
- Create : `src/http/handlers/auth/email_verification.rs` (`show` = notice, `store` = renvoi, `verify`), `resources/js/pages/auth/verify-email.tsx`
- Modify : `src/http/handlers/auth/mod.rs`, `src/routes/web.rs`
- Test : `tests/auth/email_verification.rs`

**Interfaces :**
- Produces : derrière `Authenticate` : `GET /verify-email` (`show`, `#[laravel::auth::page(verification_notice)]`, prop `status`), `POST /email/verification-notification` (`store`, `Throttle::per_minute(6).bucket("verification-resend")`), `GET /verify-email/{id}/{hash}` (`verify`, `#[laravel::auth::page(verify_email)]`, `Throttle::per_minute(6).bucket("verification-verify")`). `/dashboard` reçoit `RequireVerifiedEmail`.
- Status flashé au renvoi : `"verification-link-sent"` (valeur attendue par la page du kit). Un lien expiré ou invalide redirige vers la notice avec le status `"That verification link has expired or is invalid. Please request a new one."`.

- [ ] **Step 1 : écrire les tests qui doivent échouer.** `unverified_users_are_sent_to_the_notice` (GET `/dashboard` → `/verify-email`), `the_notice_redirects_verified_users`, `users_can_request_a_new_link` (`VerificationEmail` en file, status), `users_can_verify_their_email` (lien en file → redirection `/dashboard`, `email_verified_at` renseigné), `a_tampered_link_redirects_to_the_notice`.
- [ ] **Step 2 :** lancer les tests. Résultat attendu : FAIL.
- [ ] **Step 3 :** implémenter (voir `verification.md`).
- [ ] **Step 4 :** lancer la suite complète. Résultat attendu : PASS.
- [ ] **Step 5 :** commit `feat: add email verification`.

### Task 7 : confirmation du mot de passe

**Files :**
- Create : `src/http/middleware/require_password.rs`, `src/http/handlers/auth/password_confirmation.rs` (`show`, `store`), `resources/js/pages/auth/confirm-password.tsx`
- Modify : `src/http/middleware/mod.rs`, `src/http/handlers/auth/mod.rs`, `src/routes/web.rs`
- Test : `tests/auth/password_confirmation.rs`

**Interfaces :**
- Produces : `#[middleware] pub async fn require_password(session: Session, request: Request, next: Next) -> laravel::Result<Response>`. Si la session contient `auth.password_confirmed_at` (timestamp Unix en secondes) datant de moins de 10 800 s, la requête passe. Sinon, l'URL est mémorisée comme « intended » (même mécanisme que `Authenticate` ; voir `authentication.md` ou `responses.md`, sinon `session.put("url.intended", …)`) et l'utilisateur est redirigé vers `/user/confirm-password`.
- `GET|POST /user/confirm-password` derrière `Authenticate`. `store` valide `ConfirmPassword { password: Password (required, current_password) }`, enregistre `auth.password_confirmed_at = now` et renvoie `Redirect::intended(dashboard::show, ())`.

- [ ] **Step 1 : écrire les tests qui doivent échouer.** Monter `require_password` sur une route de test, ou attendre la Tâche 9 et tester sur `/settings/security`. Cas : `the_confirm_page_renders`, `unconfirmed_users_are_sent_to_confirm` (redirection vers `/user/confirm-password`), `confirming_returns_to_the_intended_page`, `a_wrong_password_is_rejected` (erreur sur `password`), `a_recent_confirmation_lets_the_user_through` (cookies repris de la réponse de confirmation).
- [ ] **Step 2 :** lancer les tests. Résultat attendu : FAIL.
- [ ] **Step 3 :** implémenter.
- [ ] **Step 4 :** lancer la suite complète. Résultat attendu : PASS.
- [ ] **Step 5 :** commit `feat: add password confirmation`.

> Si les tests de cette tâche dépendent de `/settings/security`, fusionner les Tâches 7 et 9 au moment de l'exécution plutôt que de créer une route de test fictive.

### Task 8 : paramètres — profil et suppression du compte

**Files :**
- Create : `src/http/handlers/settings/mod.rs`, `src/http/handlers/settings/profile.rs` (`edit`, `update`, `destroy`), `resources/js/pages/settings/profile.tsx`
- Modify : `src/http/handlers/mod.rs`, `src/routes/web.rs`
- Test : `tests/settings/profile.rs`

**Interfaces :**
- Produces : `GET /settings` → redirection vers `/settings/profile`. `GET|PATCH /settings/profile` (`Authenticate`), `DELETE /settings/profile` (`Authenticate` + `RequireVerifiedEmail`). Props de `edit` : `mustVerifyEmail: true`, `status`.
- `UpdateProfile { name (required, max_length(255)), email (lowercase, required, email, max_length(255), unique(User::email) en ignorant l'utilisateur courant — voir `validation.md`) }`. Si l'email change : `email_verified_at = None` et `send_link`. Redirection arrière avec un flash toast (`inertia::flash`, selon le format attendu par `use-flash-toast` du kit).
- `DeleteAccount { password: Password (required, current_password) }` → `auth.logout()`, `user.delete()`, redirection vers `/`.

- [ ] **Step 1 : écrire les tests qui doivent échouer.** `the_profile_page_renders`, `profile_can_be_updated` (`email_verified_at` remis à zéro, `VerificationEmail` en file), `unchanged_email_stays_verified`, `email_cannot_be_changed_to_a_taken_one` (erreur sur `email`, pas de 500), `users_can_delete_their_account` (`assert_guest`, utilisateur introuvable), `a_wrong_password_does_not_delete_the_account` (erreur sur `password`, utilisateur toujours présent et connecté).
- [ ] **Step 2 :** lancer les tests. Résultat attendu : FAIL.
- [ ] **Step 3 :** implémenter (le composant `delete-user.tsx` a été porté à la Tâche 1).
- [ ] **Step 4 :** lancer la suite complète. Résultat attendu : PASS.
- [ ] **Step 5 :** commit `feat: add profile settings`.

### Task 9 : paramètres — sécurité (mot de passe) et apparence

**Files :**
- Create : `src/http/handlers/settings/security.rs` (`edit`), `src/http/handlers/settings/password.rs` (`update`), `resources/js/pages/settings/security.tsx`, `resources/js/pages/settings/appearance.tsx`
- Modify : `src/routes/web.rs`, `src/http/middleware/handle_inertia_requests.rs` ou `resources/views/app.html` (apparence)
- Test : `tests/settings/security.rs`, `tests/settings/appearance.rs`

**Interfaces :**
- Consumes : `require_password` (Tâche 7).
- Produces : derrière `Authenticate` + `RequireVerifiedEmail` : `GET /settings/security` (+ `require_password`, prop `passwordRules: "minlength: 8;"`), `PUT /settings/password` (`Throttle::per_minute(6).bucket("password-update")`, formulaire `UpdatePassword` de `authentication.md#changing-a-password`, puis `auth.update_password` et un flash toast), `GET /settings/appearance` (`route.inertia`).
- Apparence : le cookie `appearance` (`light|dark|system`, écrit par `use-appearance` côté client) est lu au rendu. Le `<html>` reçoit `class="dark"` quand il vaut `dark`, et le script inline du kit gère `system`. À faire via les données partagées des vues (`views.md`) ou `root_view`.

- [ ] **Step 1 : écrire les tests qui doivent échouer.** `the_security_page_requires_a_recent_confirmation`, `the_security_page_renders_after_confirmation`, `password_can_be_updated` (connexion avec le nouveau mot de passe OK), `the_current_password_must_match` (erreur sur `current_password`), `the_appearance_page_renders`, `a_dark_appearance_cookie_renders_the_dark_class` (`assert_see("class=\"dark\"")` ou équivalent).
- [ ] **Step 2 :** lancer les tests. Résultat attendu : FAIL.
- [ ] **Step 3 :** implémenter. Dans la page Security, ne porter que le bloc « Update password ».
- [ ] **Step 4 :** lancer la suite complète. Résultat attendu : PASS.
- [ ] **Step 5 :** commit `feat: add security and appearance settings`.

### Task 10 : Welcome, vérification de bout en bout, PR

**Files :**
- Modify : `resources/js/pages/Welcome.tsx`, `README.md` (section « What's included » et identifiants du seeder)

- [ ] **Step 1 :** ajouter à Welcome un en-tête avec `Log in` / `Register`, ou `Dashboard` si `auth.user` est défini, comme sur la page welcome du kit. Garder le terrain WebGPU.
- [ ] **Step 2 :** suite complète : `cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && npm run types:check && npm run check && npm run build`. Résultat attendu : tout est vert.
- [ ] **Step 3 :** parcours manuel (`laravel migrate`, `laravel db:seed`, `npm run dev`) : inscription → lien de vérification dans les logs → vérification → dashboard → modification du profil → sécurité (confirmation) → changement du mot de passe → apparence sombre → déconnexion → mot de passe oublié → réinitialisation → connexion. Noter tout écart.
- [ ] **Step 4 :** commit `docs: describe starter kit features`, push, puis PR intitulée `feat: add React starter kit (auth, dashboard, settings)`.
