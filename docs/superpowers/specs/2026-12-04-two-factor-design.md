# Starter kit React (phase 2a) — authentification à deux facteurs

## Intention

Ce dépôt est le modèle de départ des futurs projets de Maxime en Laravel for Rust. La phase 1 (PR #2) a porté le starter kit React officiel sans la 2FA ni les passkeys. Cette phase ajoute la **2FA TOTP du kit officiel, à l'identique** (Fortify `twoFactorAuthentication` avec `confirm: true` et `confirmPassword: true`). Ainsi, tout projet démarré depuis ce modèle a d'emblée la même protection de compte que `laravel new`. Les passkeys feront l'objet d'un chantier séparé (phase 2b).

Kit de référence : `laravel/react-starter-kit`, commit `5610461b527634fe68793ed6921b3473b38d9d5c`, le même que pour la phase 1.

## Objectifs

- **Activation** depuis la page Security, qui passe déjà par la confirmation du mot de passe (`require_password`) : l'utilisateur clique sur « Enable 2FA », ce qui génère un secret et les codes de récupération. Un modal affiche le QR code (SVG) et la clé de saisie manuelle, puis demande un code à 6 chiffres. La 2FA n'est active qu'une fois ce code validé (`two_factor_confirmed_at` est alors renseigné).
- **Gestion** une fois la 2FA active : afficher les codes de récupération, les régénérer, désactiver la 2FA.
- **Connexion** : pour un compte dont la 2FA est confirmée, la connexion par email et mot de passe ne connecte pas l'utilisateur. Elle l'envoie vers `/two-factor-challenge`, qui accepte un code TOTP ou un code de récupération. Un code de récupération utilisé ne peut plus servir.
- **Interface** identique au kit : `manage-two-factor`, `two-factor-setup-modal`, `two-factor-recovery-codes`, le hook `use-two-factor-auth`, `ui/input-otp` et la page `auth/two-factor-challenge`. Dans les pages, types et composants déjà portés, les blocs `@chisel-2fa` sont réintégrés.
- Des tests de feature HTTP couvrent chaque parcours.

## Non-objectifs

- Les passkeys (phase 2b).
- Une 2FA obligatoire pour tous ou par rôle : le kit n'en propose pas.
- Les codes par SMS ou par email.
- L'option Fortify `window` (tolérance de décalage d'horloge) : on garde la valeur par défaut du kit.

## Anti-objectifs

- Laisser fuiter le secret ou les codes de récupération : ni dans les props Inertia partagées (`auth.user`), ni dans les logs, ni en clair en base.
- Laisser deviner un code : le challenge 2FA doit être limité en nombre d'essais.
- Permettre de rejouer un code TOTP déjà utilisé dans sa fenêtre de validité.
- Une connexion partielle qui donnerait accès à quoi que ce soit avant la validation du second facteur.

## Contraintes

- Framework `laravel-rust 0.1.5`. Les API se lisent dans la doc installée : `encryption.md` (« Encrypting model columns »), `authentication.md` (`validate` + `login`, throttling), `validation.md` (`invalid!`, error bags nommés), `rate-limiting.md`, `inertia.md` (flash, JSON), `testing.md` (time travel, `assert_inertia`), `migrations.md`.
- Ne jamais déduire une API du Laravel PHP.
- Le framework n'a ni TOTP ni QR code : il faut deux crates, `totp-rs` pour les codes et `qrcode` (feature SVG) pour le QR code.
- Conventions de `AGENTS.md` : handlers par ressource, avec un sous-module ciblé dès qu'une action sort du CRUD ; migrations uniquement en avant ; tests de feature à plat dans `tests/`.
- La CI (`Rust` et `Frontend`) doit rester verte. La PR part de `main` sur `feat/two-factor` et sera squash-mergée.

## Approches envisagées

1. **`totp-rs` + colonnes chiffrées sur `users` (retenue).** `totp-rs` est la crate de référence pour la RFC 6238 et fournit aussi l'URL `otpauth://`. On ajoute trois colonnes, comme dans le kit : `two_factor_secret` (chiffrée), `two_factor_recovery_codes` (liste chiffrée) et `two_factor_confirmed_at`. Le schéma est le même que dans Laravel, ce qui facilite la comparaison avec le kit.
2. **TOTP codé à la main** (HMAC-SHA1 + troncature). Écartée : c'est peu de code, mais c'est du code de sécurité qu'il faudrait maintenir et auditer nous-mêmes.
3. **Table séparée pour les codes de récupération.** Écartée : rien dans le kit ne l'exige, et une liste chiffrée dans une colonne suffit pour 8 codes.

## Décisions prises

- 2FA du kit à l'identique, passkeys plus tard (choix de Maxime).
- `totp-rs`, colonnes chiffrées sur `users`, portage des composants du kit (choix de Maxime, sur recommandation).

## Choix de Claude (à relire)

- **Comportement aligné sur Fortify** :
  - Le secret fait 160 bits et est encodé en base32. Le code a 6 chiffres, une période de 30 s, et l'algorithme est SHA1 : c'est ce qu'acceptent toutes les applications d'authentification.
  - Il y a **8 codes de récupération** au format Fortify (`xxxxxxxxxx-xxxxxxxxxx`, aléatoires).
  - Un code de récupération utilisé est **remplacé** par un nouveau, comme dans Fortify, si bien qu'il en reste toujours 8.
  - Un code TOTP déjà accepté est refusé s'il est rejoué : on garde en cache le dernier pas de temps utilisé par utilisateur, comme Fortify.
- **Routes** : on reprend les URLs Fortify, que le front cible déjà via le kit. Elles sont toutes derrière `Authenticate` + `RequireVerifiedEmail` + `require_password` (`confirmPassword: true`), sauf le challenge :
  - `POST /user/two-factor-authentication` active la 2FA, `DELETE` sur la même URL la désactive.
  - `POST /user/confirmed-two-factor-authentication` confirme avec un code. En cas d'erreur, celle-ci va dans l'error bag `confirmTwoFactorAuthentication`, attendu par le modal du kit.
  - `GET /user/two-factor-qr-code` renvoie du JSON `{ svg, url }`.
  - `GET /user/two-factor-secret-key` renvoie du JSON `{ secretKey }`.
  - `GET /user/two-factor-recovery-codes` renvoie la liste en JSON. `POST` sur la même URL régénère les codes.
  - `GET|POST /two-factor-challenge`, derrière `RedirectIfAuthenticated`. Sans connexion en attente dans la session, l'utilisateur est redirigé vers `/login`.
- **Flux de connexion** :
  - `session::store` appelle `auth.validate`. Si la 2FA de l'utilisateur est confirmée, l'id de l'utilisateur et le choix « remember me » sont mis en session (`login.id`, `login.remember`), puis on redirige vers `/two-factor-challenge`. Sinon, la connexion se fait comme aujourd'hui.
  - Le throttling de la connexion (5/min par email + IP) est conservé tel quel.
  - Le challenge, une fois réussi, appelle `auth.login(&user).remember(..)`, vide les clés `login.*` et renvoie vers la page initialement demandée (`Redirect::intended(dashboard::show)`).
- **Limitation du challenge** : 5 essais par minute par `login.id` + IP, avec une erreur affichée sur le champ (`code` ou `recovery_code`) plutôt qu'une page 429, sur le même modèle que la connexion.
- **Props** :
  - La page Security reçoit `canManageTwoFactor: true`, `twoFactorEnabled` (2FA confirmée) et `requiresConfirmation: true`.
  - `auth.user` expose `two_factor_enabled: bool`, comme le type du kit, mais jamais le secret ni les codes (`#[serde(skip)]`).
- **Organisation serveur** :
  - `src/http/handlers/settings/two_factor/` : `authentication.rs` (`store`/`destroy`), `confirmation.rs` (`store`), `qr_code.rs` (`show`), `secret_key.rs` (`show`), `recovery_codes.rs` (`index`/`store`).
  - `src/http/handlers/auth/two_factor_challenge.rs` (`create`/`store`).
  - La logique TOTP et les codes de récupération restent dans `src/models/user.rs`, ou dans un petit module à côté si le fichier grossit trop.
- **Confirmation expirée sur les endpoints JSON** : quand la requête attend du JSON (`request.wants_json()`, cas des appels `useHttp` du hook) et que la confirmation du mot de passe est absente ou expirée, `require_password` répond **423** au lieu de rediriger, comme `RequirePassword` dans Laravel. Les visites Inertia et HTML gardent la redirection actuelle. Le test « accès refusé sans confirmation » vérifie les deux cas.
- **Réintégration des blocs 2FA** : les marqueurs `@chisel-2fa` ont été supprimés en phase 1, avec leur contenu. Le builder reprend donc le contenu 2FA du kit au commit de référence, dans `settings/security.tsx`, le type `User` (`two_factor_enabled`) et tout autre fichier déjà porté qui en contient, en traduisant Wayfinder vers `routes.ts`. Les nouvelles URLs s'ajoutent à `resources/js/routes.ts` (groupe `twoFactor` : `enable`, `confirm`, `qrCode`, `secretKey`, `recoveryCodes`, `challenge`).
- **Migration** : une nouvelle migration ajoute les trois colonnes à `users`.
- **Factory** : un état `with_two_factor()` pour les tests.

## Laissé au builder

- Le détail des modules et des fonctions, dans le respect des conventions.
- Les versions exactes des crates et de `input-otp`.
- Le format de stockage exact des colonnes chiffrées, suivant `encryption.md`.
- Le mécanisme de cache anti-rejeu (store par défaut du framework).

## Critères de réussite

- `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `npm run types:check`, `npm run check` et `npm run build` passent.
- Les tests couvrent :
  - activation puis confirmation ;
  - un code de confirmation faux, dont l'erreur arrive dans l'error bag `confirmTwoFactorAuthentication` ;
  - les endpoints JSON du QR code, de la clé et des codes, ainsi que l'accès refusé sans confirmation du mot de passe ;
  - la régénération des codes et la désactivation ;
  - une connexion avec 2FA qui redirige vers le challenge sans authentifier ;
  - le challenge avec un code TOTP valide, avec un code faux, avec un code de récupération (consommé et remplacé) et avec un code rejoué ;
  - le blocage du challenge après 5 essais ;
  - le challenge sans connexion en attente, qui redirige vers `/login` ;
  - l'absence du secret et des codes dans les props.
- En local, le parcours fonctionne avec une vraie application d'authentification (Google Authenticator, 1Password…) : activer, scanner, confirmer, se déconnecter, se reconnecter avec le code, puis avec un code de récupération.
