# Authentification à deux facteurs (phase 2a) — plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal :** ajouter au modèle la 2FA TOTP du starter kit React officiel : activation confirmée par un code, codes de récupération, challenge à la connexion.

**Architecture :** trois colonnes sur `users`, dont deux chiffrées avec `Encrypted<T>`. La logique TOTP s'appuie sur `totp-rs` et le QR code sur `qrcode`, le tout dans `src/models/two_factor.rs`. Les endpoints de gestion reprennent les URLs Fortify et sont tous protégés par `require_password`, qui renvoie 423 aux requêtes JSON. À la connexion, si la 2FA est confirmée, on met l'utilisateur en attente en session au lieu de le connecter, puis il passe par `/two-factor-challenge`. Les composants du kit sont portés tels quels.

**Tech Stack :** Rust `laravel-rust 0.1.5`, `totp-rs`, `qrcode` (feature svg), Inertia v3, React 19, `input-otp`.

**Spec :** `docs/superpowers/specs/2026-12-04-two-factor-design.md`

## Global Constraints

- **Source du kit** : `laravel/react-starter-kit` au commit `5610461b527634fe68793ed6921b3473b38d9d5c`. Lecture : `gh api "repos/laravel/react-starter-kit/contents/<path>?ref=5610461b527634fe68793ed6921b3473b38d9d5c" --jq .content | base64 -d`.
- **Portage** : le contenu des blocs `@chisel-2fa` du kit est réintégré, sans les marqueurs. Rien de `@chisel-passkeys`. Wayfinder est remplacé par `resources/js/routes.ts`, avec une `method` explicite. Chaque prop et attribut du kit est conservé.
- **Interface en anglais**, avec les textes du kit tels quels. Messages côté Rust, mot pour mot (textes de Fortify) :
  - code faux : `"The provided two factor authentication code was invalid."`
  - code de récupération faux : `"The provided two factor recovery code was invalid."`
- **TOTP** :
  - secret de 160 bits encodé en base32, 6 chiffres, période de 30 s, SHA1 ;
  - tolérance de ±1 pas (fenêtre par défaut de Fortify) ;
  - un pas déjà utilisé par un utilisateur est refusé, via `cache::add("two-factor:{user_id}:{step}", true, 2.minutes())`.
- **Codes de récupération** : 8 codes au format `xxxxxxxxxx-xxxxxxxxxx` (deux fois 10 caractères alphanumériques aléatoires). Un code utilisé est remplacé par un nouveau.
- **Colonnes** :
  - `two_factor_secret` : `text`, nullable, `Option<Encrypted<String>>` ;
  - `two_factor_recovery_codes` : `text`, nullable, `Option<Encrypted<Vec<String>>>` ;
  - `two_factor_confirmed_at` : `timestamp`, nullable.
  - Les deux premières sont marquées `#[serde(skip)]`.
- **Session** : la connexion en attente utilise les clés `login.id` (u64) et `login.remember` (bool).
- **Docs du framework** à lire avant d'utiliser une API : chemin donné par `bash .agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`. Fichiers : `encryption.md` (« Encrypting model columns »), `cache.md` (`cache::add`), `validation.md` (error bags : `#[validate(..., form = "…")]`), `requests.md` (`wants_json`), `authentication.md` (`validate` + `login`), `rate-limiting.md`, `migrations.md`, `testing.md` (time travel, `assert_inertia`, JSON). Ne jamais deviner une API à partir de Laravel PHP.
- **Conventions des tests** : fichiers à plat dans `tests/`, `app::models::User`, `acting_as`, `with_cookies_from`, `assert_invalid`.
- **Branche et vérifications** :
  - branche `feat/two-factor`, PR vers `main` en squash, titre Conventional Commits ;
  - chaque tâche finit avec une suite verte : `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, plus `npm run types:check && npm run check && npm run build` dès qu'elle touche au front.

## Review Focus

1. **Rejouer un code TOTP valide** (même code soumis deux fois de suite au challenge) : le second envoi est refusé avec une erreur sur `code`. → Tâche 3.
2. **Code de récupération déjà utilisé** : refusé, et la liste contient toujours 8 codes, sans l'ancien. → Tâche 3.
3. **Visite directe de `/two-factor-challenge` sans connexion en attente**, ou session expirée : redirection vers `/login`, jamais d'erreur 500. → Tâche 3.
4. **Désactiver puis réactiver la 2FA** : nouveau secret, et l'ancien code n'est plus accepté. → Tâche 2.
5. **Fuite du secret** : ni `two_factor_secret` ni `two_factor_recovery_codes` dans `auth.user`, ni dans aucune page, même la 2FA active. → Tâche 1.

---

### Task 1 : colonnes, modèle et logique TOTP

**Files :**
- Modify : `Cargo.toml` (+ `Cargo.lock`), `src/models/user.rs`, `src/models/mod.rs`, `src/http/middleware/handle_inertia_requests.rs`
- Create : `database/migrations/<horodatage>_add_two_factor_columns_to_users_table.rs` (via `laravel make:migration` ou à la main selon `migrations.md`), `src/models/two_factor.rs`
- Test : `tests/two_factor.rs`, `tests/shared_props.rs`

**Interfaces :**
- Produces :
  - **Champs de `User`** : `two_factor_secret: Option<Encrypted<String>>`, `two_factor_recovery_codes: Option<Encrypted<Vec<String>>>`, `two_factor_confirmed_at: Option<Timestamp>`.
  - **Méthode de `User`** : `pub fn has_two_factor_enabled(&self) -> bool`, vraie si `two_factor_confirmed_at.is_some()`.
  - **Fonctions de `src/models/two_factor.rs`** :
    - `pub fn generate_secret() -> String`
    - `pub fn generate_recovery_codes() -> Vec<String>`
    - `pub fn generate_recovery_code() -> String`
    - `pub fn otpauth_url(secret: &str, email: &str) -> laravel::Result<String>` : émetteur = `laravel::config().app.name`, compte = email.
    - `pub fn qr_code_svg(url: &str) -> String` : `<svg>` autonome, 192 px.
    - `pub async fn verify_code(user_id: u64, secret: &str, code: &str) -> laravel::Result<bool>` : tolérance de ±1 pas et anti-rejeu via `cache::add`.
    - `pub fn current_code(secret: &str) -> String` : code du pas courant d'après `laravel::now()`, pour les tests et le calcul.
  - **Factory** : `UserFactory::with_two_factor(self) -> Self`, avec secret = `TEST_TWO_FACTOR_SECRET` (`pub const` dans `two_factor.rs`, base32 valide), 8 codes générés, `two_factor_confirmed_at = now`.
  - **Props partagées** : `auth.user.two_factor_enabled: bool`.

- [ ] **Step 1 : écrire les tests qui doivent échouer** (`tests/two_factor.rs`)
  - `recovery_codes_have_the_fortify_shape` : 8 codes, chacun correspond à `^[A-Za-z0-9]{10}-[A-Za-z0-9]{10}$`, tous différents.
  - `the_current_code_is_accepted_once` :
    ```rust
    let code = two_factor::current_code(TEST_TWO_FACTOR_SECRET);
    assert!(two_factor::verify_code(1, TEST_TWO_FACTOR_SECRET, &code).await?);
    assert!(!two_factor::verify_code(1, TEST_TWO_FACTOR_SECRET, &code).await?);
    ```
  - `a_wrong_code_is_rejected` : `"000000"` ou tout code différent de ceux des pas -1, 0 et +1 → `false`.
  - `a_code_from_two_steps_ago_is_rejected` : prendre le code courant, `app.travel(61.seconds())`, puis `verify_code` → `false`.
  - `the_secret_is_encrypted_at_rest` : un utilisateur `with_two_factor()`, puis une requête brute sur `users.two_factor_secret` → la valeur stockée est différente de `TEST_TWO_FACTOR_SECRET`.

  Dans `tests/shared_props.rs` :
  - `two_factor_state_is_shared_without_secrets` : utilisateur `with_two_factor()` → `.equals("auth.user.two_factor_enabled", true)`, `.missing("auth.user.two_factor_secret")`, `.missing("auth.user.two_factor_recovery_codes")`.
  - Le test invité existant reste inchangé. Un utilisateur sans 2FA a `two_factor_enabled == false`.
- [ ] **Step 2 :** lancer `cargo test --test two_factor --test shared_props`. Résultat attendu : FAIL (le module n'existe pas).
- [ ] **Step 3 :** implémenter dans cet ordre : migration, champs et factory, `two_factor.rs`, puis la prop `two_factor_enabled`. Pour la prop, sérialiser l'utilisateur puis insérer le champ dans `share`, ou un équivalent idiomatique.
- [ ] **Step 4 :** lancer la suite complète. Résultat attendu : PASS.
- [ ] **Step 5 :** commit `feat: add two-factor columns and TOTP helpers`.

### Task 2 : gestion de la 2FA (endpoints, 423 JSON, props de Security)

**Files :**
- Create : `src/http/handlers/settings/two_factor/{mod.rs,authentication.rs,confirmation.rs,qr_code.rs,secret_key.rs,recovery_codes.rs}`
- Modify : `src/http/handlers/settings/mod.rs`, `src/http/handlers/settings/security.rs`, `src/http/middleware/require_password.rs`, `src/routes/web.rs`
- Test : `tests/settings_two_factor.rs`, `tests/auth_password_confirmation.rs`

**Interfaces :**
- Consumes : Tâche 1 (champs, `two_factor::*`, factory).
- Produces : les routes suivantes, toutes derrière `Authenticate` + `RequireVerifiedEmail` + `require_password` :

  | Méthode | URL | Handler | Réponse |
  |---|---|---|---|
  | `POST` | `/user/two-factor-authentication` | `authentication::store` | Si la 2FA n'est pas confirmée : nouveau secret, 8 codes, `confirmed_at = None`. Si elle est déjà confirmée : rien. Puis `Redirect::back()`. |
  | `DELETE` | `/user/two-factor-authentication` | `authentication::destroy` | Remet les 3 colonnes à `None`, puis `Redirect::back()`. |
  | `POST` | `/user/confirmed-two-factor-authentication` | `confirmation::store` | Formulaire `ConfirmTwoFactor { code }` avec `#[validate(authenticated, form = "confirmTwoFactorAuthentication")]`. Si `verify_code` échoue : `invalid!(code => "The provided two factor authentication code was invalid.")`. Sinon `confirmed_at = now`, puis `Redirect::back()`. Si aucun secret n'existe : même erreur. |
  | `GET` | `/user/two-factor-qr-code` | `qr_code::show` | `Json({ "svg": …, "url": … })`, ou 404 s'il n'y a pas de secret. |
  | `GET` | `/user/two-factor-secret-key` | `secret_key::show` | `Json({ "secretKey": … })`, ou 404 s'il n'y a pas de secret. |
  | `GET` | `/user/two-factor-recovery-codes` | `recovery_codes::index` | `Json([...])` (tableau de chaînes), ou 404 s'il n'y a pas de secret. |
  | `POST` | `/user/two-factor-recovery-codes` | `recovery_codes::store` | Régénère les 8 codes, puis `Redirect::back()`. |

- `security::edit` renvoie en plus `canManageTwoFactor: true`, `twoFactorEnabled: user.has_two_factor_enabled()` et `requiresConfirmation: true`.
- `require_password` : si la confirmation manque ou a expiré et que `request.wants_json()` est vrai, réponse **423** sans redirection et sans écrire `url.intended`. Sinon, le comportement actuel est conservé.

- [ ] **Step 1 : écrire les tests qui doivent échouer** (`tests/settings_two_factor.rs`). Chaque test confirme d'abord le mot de passe via `POST /user/confirm-password` puis enchaîne avec `with_cookies_from`. Prévoir une petite fonction de test qui renvoie la réponse de confirmation.
  - `enabling_generates_an_unconfirmed_secret` : POST enable → `two_factor_secret` présent, 8 codes, `two_factor_confirmed_at` à `None`.
  - `enabling_twice_keeps_a_confirmed_secret` : un utilisateur `with_two_factor()` qui POST enable garde le même secret.
  - `the_qr_code_and_secret_key_are_returned_as_json` : après enable, `GET /user/two-factor-qr-code` avec `Accept: application/json` → `json["svg"]` commence par `<svg`, `json["url"]` commence par `otpauth://totp/`. `GET /user/two-factor-secret-key` → `json["secretKey"]` égal au secret en base.
  - `a_valid_code_confirms_two_factor` : POST confirm avec `two_factor::current_code(&secret)` → `two_factor_confirmed_at` est renseigné.
  - `a_wrong_code_is_reported_in_its_error_bag` : POST confirm avec `"000000"` → erreur sur `code` dans le bag `confirmTwoFactorAuthentication` (assertion de session selon `testing.md`), et `confirmed_at` reste `None`.
  - `recovery_codes_can_be_listed_and_regenerated` : utilisateur `with_two_factor()`. GET → tableau de 8. POST → 8 nouveaux codes, tous différents des anciens.
  - `disabling_clears_two_factor` : DELETE → les 3 colonnes sont à `None`.
  - `re_enabling_after_disable_rotates_the_secret` *(Review Focus 4)* : `with_two_factor()`, DELETE, POST enable → le nouveau secret est différent de `TEST_TWO_FACTOR_SECRET`.
  - `json_requests_without_a_recent_confirmation_get_423` : `acting_as` sans confirmation, `GET /user/two-factor-qr-code` avec `Accept: application/json` → statut 423.
  - `browser_requests_without_a_recent_confirmation_are_redirected` : `POST /user/two-factor-authentication` sans confirmation → redirection vers `/user/confirm-password`.
  - `the_security_page_shares_two_factor_state` : après confirmation, `GET /settings/security` → `.equals("canManageTwoFactor", true)`, `.equals("twoFactorEnabled", false)`, `.equals("requiresConfirmation", true)`, `.equals("passwordRules", "minlength: 8;")`. Avec `with_two_factor()`, `twoFactorEnabled` vaut `true`.
- [ ] **Step 2 :** lancer `cargo test --test settings_two_factor`. Résultat attendu : FAIL (404).
- [ ] **Step 3 :** implémenter les handlers, les routes, la branche 423 et les props de Security.
- [ ] **Step 4 :** lancer la suite complète. Résultat attendu : PASS.
- [ ] **Step 5 :** commit `feat: add two-factor management endpoints`.

### Task 3 : connexion avec challenge 2FA

**Files :**
- Create : `src/http/handlers/auth/two_factor_challenge.rs` (`create`, `store`), `resources/js/pages/auth/two-factor-challenge.tsx`, `resources/js/components/ui/input-otp.tsx`
- Modify : `src/http/handlers/auth/session.rs`, `src/http/handlers/auth/mod.rs`, `src/routes/web.rs`, `resources/js/routes.ts`, `resources/js/hooks/use-two-factor-auth.ts` (créer uniquement `OTP_MAX_LENGTH` si le hook n'existe pas encore ; le hook complet arrive en Tâche 4), `package.json` (`input-otp`)
- Test : `tests/auth_two_factor_challenge.rs`

**Interfaces :**
- Consumes : Tâche 1 (`verify_code`, `generate_recovery_code`, `has_two_factor_enabled`, factory).
- Produces :
  - **Routes** : `GET|POST /two-factor-challenge` (`RedirectIfAuthenticated`). `routes.ts` reçoit le groupe `twoFactor` : `{ enable: '/user/two-factor-authentication', confirm: '/user/confirmed-two-factor-authentication', qrCode: '/user/two-factor-qr-code', secretKey: '/user/two-factor-secret-key', recoveryCodes: '/user/two-factor-recovery-codes', challenge: '/two-factor-challenge' }`.
  - **`session::store`** : même throttle qu'aujourd'hui. Le login passe par `auth.validate(&email, &password)`.
    - `None` : `rate_limit::hit`, puis `invalid!(email => "These credentials do not match our records.")`.
    - `Some(user)` avec 2FA confirmée : `rate_limit::clear`, puis `session.put("login.id", user.id)` et `session.put("login.remember", remember)`, puis redirection vers `two_factor_challenge::create`.
    - Sinon : `auth.login(&user).remember(..)`, puis `Redirect::intended(dashboard::show, ())`.
  - **`two_factor_challenge::create`** : sans `login.id`, ou si l'utilisateur est introuvable ou n'a pas de 2FA, redirection vers `/login`. Sinon rendu de `auth/two-factor-challenge`.
  - **`two_factor_challenge::store`** : formulaire `TwoFactorChallenge { code: Option<String>, recovery_code: Option<String> }`.
    - Throttle avec la clé `two-factor:{login.id}|{ip}` et `Limit::per_minute(5)`. Quand il est atteint : `invalid!` sur `code`, ou sur `recovery_code` si c'est le champ envoyé, avec le message de la connexion (`"Too many login attempts. Please try again in {seconds} seconds."`).
    - Code TOTP faux : `hit`, puis le message Fortify sur `code`. Code de récupération faux : `hit`, puis le message Fortify sur `recovery_code`.
    - Code de récupération valide : on le remplace dans la liste par `generate_recovery_code()`.
    - Succès : `clear`, `auth.login(&user).remember(login.remember)`, on retire `login.id` et `login.remember`, puis `Redirect::intended(dashboard::show, ())`.

- [ ] **Step 1 : écrire les tests qui doivent échouer** (`tests/auth_two_factor_challenge.rs`). Chaque test passe par un vrai `POST /login` et `with_cookies_from`.
  - `users_without_two_factor_log_in_directly` : comportement actuel, redirection vers `/dashboard` et `assert_authenticated`.
  - `two_factor_users_are_sent_to_the_challenge` : `with_two_factor()` → redirection vers `/two-factor-challenge`, et `assert_guest`.
  - `the_challenge_page_renders` : composant `auth/two-factor-challenge`.
  - `the_challenge_without_a_pending_login_redirects_to_login` *(Review Focus 3)* : `GET /two-factor-challenge` sans session → `/login`, de même pour le POST.
  - `a_valid_code_logs_the_user_in` : `code = current_code(TEST_TWO_FACTOR_SECRET)` → redirection vers `/dashboard` et `assert_authenticated_as(&user)`.
  - `a_wrong_code_is_rejected` : `assert_invalid(&["code"])` et `assert_guest`.
  - `a_replayed_code_is_rejected` *(Review Focus 1)* : se connecter avec le code, se déconnecter, se reconnecter (`POST /login`), puis soumettre le même code dans le même pas → `assert_invalid(&["code"])`.
  - `a_recovery_code_logs_in_once_and_is_replaced` *(Review Focus 2)* : utiliser `codes[0]` → authentifié. En base, il y a toujours 8 codes et `codes[0]` n'en fait plus partie. Une deuxième connexion avec `codes[0]` → `assert_invalid(&["recovery_code"])`.
  - `the_challenge_is_throttled_after_five_failures` : 5 codes faux, puis le bon code → `assert_invalid(&["code"])` et `assert_guest`.
  - `remember_is_carried_through_the_challenge` : `remember=on` au login, puis code valide → la réponse pose le cookie remember (nom selon `authentication.md`).
- [ ] **Step 2 :** lancer `cargo test --test auth_two_factor_challenge`. Résultat attendu : FAIL.
- [ ] **Step 3 :** implémenter le serveur, porter `auth/two-factor-challenge.tsx` et `ui/input-otp.tsx`, ajouter `input-otp` aux dépendances. Le formulaire fait `<Form action={routes.twoFactor.challenge} method="post">`.
- [ ] **Step 4 :** lancer la suite complète, front compris. Résultat attendu : PASS. Les tests de connexion existants (`tests/auth_login.rs`) restent verts.
- [ ] **Step 5 :** commit `feat: add two-factor login challenge`.

### Task 4 : interface de gestion dans Security, README

**Files :**
- Create (portés du kit) : `resources/js/components/manage-two-factor.tsx`, `two-factor-setup-modal.tsx`, `two-factor-recovery-codes.tsx`, `resources/js/hooks/use-two-factor-auth.ts` (en entier)
- Modify : `resources/js/pages/settings/security.tsx` (on réintègre le bloc 2FA et le type `Props`), `resources/js/types/auth.ts` (`two_factor_enabled?: boolean` ; `TwoFactorSetupData` et `TwoFactorSecretKey` si le kit les utilise), `README.md`

**Interfaces :**
- Consumes : routes de la Tâche 2 via `routes.twoFactor.*` (Tâche 3), props `canManageTwoFactor`, `twoFactorEnabled` et `requiresConfirmation` (Tâche 2).
- Traduction Wayfinder :
  - formulaires : `enable.form()` devient `action={routes.twoFactor.enable} method="post"`, `disable` devient `method="delete"` sur la même URL, `confirm` devient `routes.twoFactor.confirm` + `method="post"` + `errorBag="confirmTwoFactorAuthentication"` (en gardant l'accès `errors?.confirmTwoFactorAuthentication?.code` du kit s'il reste valide), `regenerateRecoveryCodes` devient `routes.twoFactor.recoveryCodes` + `method="post"` ;
  - appels `useHttp` : `submit(qrCode())` devient l'appel GET équivalent sur `routes.twoFactor.qrCode`, selon l'API `useHttp` d'Inertia v3 installée.

- [ ] **Step 1 :** porter les fichiers et réintégrer le bloc 2FA de Security, sans rien de passkeys.
- [ ] **Step 2 :** lancer `npm run check:fix && npm run types:check && npm run check && npm run build`. Résultat attendu : aucune erreur.
- [ ] **Step 3 :** README, section « What's included » : ajouter « Two-factor authentication (TOTP, recovery codes) » et retirer la 2FA de la liste « not included yet », où restent les passkeys.
- [ ] **Step 4 :** suite complète, puis vérification manuelle avec le serveur lancé et une application TOTP réelle si possible ; sinon, le noter dans le rapport.
  - Parcours : activer, scanner, confirmer, afficher les codes, se déconnecter, se reconnecter avec le code, puis avec un code de récupération.
  - Ne pas arrêter de processus qu'on n'a pas lancés soi-même.
- [ ] **Step 5 :** commits `feat: add two-factor management UI` et `docs: mention two-factor authentication`.
