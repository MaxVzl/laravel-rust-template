# Starter kit React (phase 2b) — passkeys

## Intention

Ce dépôt est le modèle de départ des futurs projets de Maxime en Laravel for Rust. La phase 1 (PR #2) a porté le starter kit React officiel et la phase 2a (PR #4) sa 2FA. Cette phase ajoute **les passkeys du kit officiel, à l'identique**, c'est-à-dire la fonctionnalité passkeys de Fortify avec le client npm `@laravel/passkeys`. Un projet démarré depuis ce modèle offre ainsi d'emblée la connexion sans mot de passe, comme `laravel new`.

Kit de référence : `laravel/react-starter-kit`, commit `5610461b527634fe68793ed6921b3473b38d9d5c`, le même que pour les phases précédentes.

## Objectifs

- **Gestion, sur la page Security** (déjà derrière `require_password`) :
  - ajouter une passkey en lui donnant un nom ; le nom par défaut est proposé par le kit à partir du navigateur ;
  - lister les passkeys de l'utilisateur ;
  - supprimer une passkey.
- **Connexion** : le bouton « se connecter avec une passkey » de la page de login (`PasskeyVerify`) connecte l'utilisateur **sans email ni mot de passe** (credential découvrable).
- **Confirmation du mot de passe** : la page `auth/confirm-password` propose aussi une passkey, qui vaut confirmation pendant 3 h comme le mot de passe.
- **Interface identique au kit** : `manage-passkeys`, `passkey-item`, `passkey-register` et `passkey-verify`, plus les blocs `@chisel-passkeys` réintégrés dans `auth/login.tsx`, `auth/confirm-password.tsx`, `settings/security.tsx` et `types/auth.ts`.
- **Tests de feature HTTP** pour chaque parcours côté serveur.

## Non-objectifs

- Le nom de l'authentificateur déduit de l'AAGUID (« iCloud Keychain », « 1Password »…). Le champ `authenticator` reste `null`, et le composant du kit gère déjà ce cas.
- L'autofill (conditional UI) dans le champ email : le kit ne l'active pas sur sa page de login.
- Une connexion passkey-only ou la suppression du mot de passe : le mot de passe reste.
- Plusieurs domaines ou origines (`rp_id`) par application.

## Anti-objectifs

- Accepter une assertion WebAuthn sans vérifier la signature, le challenge, l'origine, l'`rp_id` et le compteur. C'est le rôle de la crate, et on ne doit jamais le contourner.
- Rejouer un challenge : chaque challenge est à usage unique et lié à la session.
- Permettre à un utilisateur de voir ou de supprimer la passkey d'un autre (404, pas 403).
- Laisser fuiter les données de credential (clé publique, compteur) dans les props, au-delà de ce que la liste affiche.

## Contraintes

- Framework `laravel-rust 0.1.5`. Les API se lisent dans la doc installée : `session.md`, `encryption.md`, `authentication.md` (`login`, `Redirect::intended`), `rate-limiting.md`, `responses.md` (JSON), `migrations.md`, `model-relationships.md`, `testing.md`. Ne jamais les déduire du Laravel PHP.
- Le framework n'a pas de WebAuthn. On utilise la crate **`webauthn-rs`** avec les features nécessaires à la connexion découvrable et à la sérialisation de l'état en session.
- Le client `@laravel/passkeys`, utilisé par le kit, impose son protocole :
  - `GET options` renvoie `{ "options": <objet publicKey> }`, où l'objet `publicKey` est le JSON WebAuthn standard qu'attend `@simplewebauthn/browser`. La version 0.2.0 du client lit `const { options } = await getJson(...)` ;
  - les `POST` envoient `{ name, credential }` à l'enregistrement et `{ credential }` à la vérification ;
  - les `POST` répondent toujours en JSON, car le client appelle `.json()` sur la réponse : `{}` pour l'enregistrement, `{ redirect }` pour la vérification ;
  - user handle WebAuthn : un UUID dérivé de façon déterministe de `users.id` (UUID v5 avec un namespace propre à l'application), car `users.id` est un entier ;
  - le client envoie `X-XSRF-TOKEN` et les cookies de même origine.
- Relying party : `rp_id` est l'hôte d'`APP_URL`, l'origine est `APP_URL`, et le nom est `APP_NAME`.
- Conventions de `AGENTS.md` : handlers par ressource, migrations en avant uniquement, tests de feature à plat dans `tests/`.
- La PR part de `main` sur `feat/passkeys` et sera squash-mergée. La CI (`Rust`, `Frontend`) doit rester verte.

## Approches envisagées

1. **`webauthn-rs` + table `passkeys` + challenge en session (retenue).** C'est la crate de référence, maintenue et auditée. Elle gère les passkeys et la connexion découvrable. Le credential est stocké en JSON dans une table du même schéma que celui du kit.
2. **WebAuthn implémenté à la main** (CBOR, COSE, attestation). Écartée : c'est beaucoup de code de sécurité à auditer nous-mêmes.
3. **Challenge stocké en cache plutôt qu'en session.** Écartée : la session lie déjà le challenge au navigateur qui l'a demandé, et on évite une clé de cache à nettoyer.

## Décisions prises

- Passkeys du kit à l'identique, avec `webauthn-rs` et le portage des composants du kit (choix de Maxime, sur recommandation).
- Comme chez Laravel, une connexion par passkey **ne repasse pas par le challenge 2FA** : la passkey est déjà un facteur fort (choix de Maxime, sur recommandation).

## Choix de Claude (à relire)

- **Table `passkeys`** : `id`, `user_id` (clé étrangère, `cascade` à la suppression de l'utilisateur, index), `name` (string), `credential_id` (string, unique, base64url), `credential` (JSON de la `Passkey` webauthn-rs, chiffré avec `Encrypted<…>`), `last_used_at` (timestamp nullable) et `timestamps`.
  - Le modèle `Passkey` et ses relations vont dans `src/models/passkey.rs`.
  - Le credential est chiffré, au-delà de ce que fait le kit, parce que le framework le permet sans effort.
- **Routes de gestion**, derrière `Authenticate` + `RequireVerifiedEmail` + `require_password` (Fortify les met derrière la confirmation du mot de passe par défaut) :
  - `GET /user/passkeys/options` : options d'enregistrement. On exclut les credentials existants de l'utilisateur et on exige une clé résidente (découvrable) avec vérification de l'utilisateur. L'état est mis en session.
  - `POST /user/passkeys` : `{ name, credential }`, avec un nom requis de 255 caractères maximum. On termine l'enregistrement à partir de l'état en session (consommé), puis on enregistre la passkey et on répond `{}`.
  - `DELETE /user/passkeys/{id}` : uniquement pour les passkeys de l'utilisateur (404 sinon), puis `Redirect::back()`, puisque le kit utilise `router.delete` puis `router.reload`.
- **Routes de connexion**, derrière `RedirectIfAuthenticated` + `Throttle::per_minute(10).bucket("passkeys")` par IP :
  - `GET /passkeys/login/options` : options de connexion découvrable, avec l'état en session.
  - `POST /passkeys/login` : `{ credential }`. On vérifie l'assertion avec l'état en session (consommé), on retrouve la passkey par `credential_id` puis l'utilisateur, on met à jour le compteur dans le credential et `last_used_at`, puis on appelle `auth.login(&user)` (qui régénère la session). La réponse est `{ "redirect": <URL intended ou /dashboard> }`.
  - En cas d'échec, credential inconnu compris : `422` avec un message générique, qui ne dit pas si le compte existe.
- **Routes de confirmation par passkey**, derrière `Authenticate` : `GET /user/confirm-password/passkey/options` et `POST /user/confirm-password/passkey`.
  - Même cérémonie, mais limitée aux credentials de l'utilisateur connecté.
  - En cas de succès, on appelle `require_password::confirm(&session)` et on répond `{ redirect }` vers l'URL intended.
  - Ces deux URLs sont à nous : le kit les tient de Wayfinder, et on les ajoute à `routes.ts`.
- **Props de la page Security** : `canManagePasskeys: true` et `passkeys` (liste triée de la plus récente à la plus ancienne), chaque élément étant `{ id, name, authenticator: null, created_at_diff, last_used_at_diff }`.
  - Les champs `*_diff` sont en anglais relatif (« 2 hours ago ») ; `last_used_at_diff` vaut `null` si la passkey n'a jamais servi.
  - Si le framework n'a pas d'utilitaire pour ce format, une petite fonction locale suffit.
- **Front** : on garde le client `@laravel/passkeys` du kit (version du kit, `^0.2.0`) avec ses routes par défaut. Les routes de confirmation lui sont passées en props, comme le fait le kit. Wayfinder est remplacé par `routes.ts` (groupe `passkeys`).
- **Organisation serveur** :
  - `src/http/handlers/settings/passkeys/` : `options.rs` (`show`) et `passkeys.rs` (`store`, `destroy`), ou un découpage équivalent par ressource ;
  - `src/http/handlers/auth/passkey_login/` (`options`, `store`) ;
  - `src/http/handlers/auth/passkey_confirmation/` ;
  - la configuration `Webauthn` est construite à partir de la config de l'application, dans un petit module partagé.
- **Tests** :
  - Un vrai authentificateur n'existe pas en test. Si `webauthn-rs` (ou une crate de test comme `webauthn-authenticator-rs` avec son authentificateur logiciel) permet de produire des réponses valides, on teste les cérémonies de bout en bout.
  - Sinon, on teste tout ce qui entoure la vérification : routes, autorisations, état en session consommé, rejet d'un credential invalide, suppression, props, throttling. Le builder documente la limite.

## Laissé au builder

- Les versions exactes et les features de `webauthn-rs`.
- Le découpage fin des modules.
- La faisabilité de l'authentificateur logiciel en test.

## Critères de réussite

- `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `npm run types:check`, `npm run check` et `npm run build` passent.
- Les tests couvrent :
  - les options d'enregistrement : format `publicKey`, credentials existants exclus, état mis en session ;
  - l'enregistrement : avec un credential valide si un authentificateur logiciel est possible, et le rejet d'un credential invalide ;
  - la suppression : celle d'une passkey de l'utilisateur, et un 404 sur celle d'un autre ;
  - les props de Security ;
  - la connexion : les options, le rejet d'un credential inconnu ou invalide (422, sans authentifier), le succès si c'est testable (connecté sans challenge 2FA, `last_used_at` mis à jour) et le throttling ;
  - la confirmation par passkey ;
  - un état de session consommé, qui ne peut pas être rejoué.
- **Vérification manuelle en local** avec un vrai navigateur (Touch ID, Windows Hello ou 1Password) : ajouter une passkey, se déconnecter, se connecter avec, confirmer le mot de passe avec, puis la supprimer.
