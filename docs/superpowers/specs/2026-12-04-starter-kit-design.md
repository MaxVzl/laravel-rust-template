# Starter kit React (phase 1) — design

## Intention

Ce dépôt doit devenir le **modèle de départ des futurs projets** de Maxime en Laravel for Rust, comme `laravel new` → starter kit React l'est en PHP. Ouvrir un nouveau projet doit donner immédiatement une application avec authentification complète, dashboard et paramètres utilisateur, avec un rendu et une organisation familiers pour qui connaît le kit officiel Laravel.

Le travail est découpé en deux chantiers. Celui-ci est la **phase 1**. La 2FA (TOTP, codes de récupération, challenge) et les passkeys feront l'objet d'un second chantier, qui viendra se brancher sur cette base.

## Objectifs

- Authentification : connexion (avec « se souvenir de moi »), inscription, mot de passe oublié et réinitialisation, vérification d'email (notice, lien, renvoi), confirmation du mot de passe, déconnexion.
- Dashboard protégé (`auth` + email vérifié), avec le layout sidebar du kit.
- Paramètres :
  - **Profil** : nom et email, avec réinitialisation de `email_verified_at` et renvoi du lien quand l'email change, plus suppression du compte après confirmation du mot de passe.
  - **Sécurité** : changement du mot de passe, derrière la confirmation du mot de passe.
  - **Apparence** : clair, sombre ou système.
- UI shadcn/ui identique au kit officiel.
- Un test de feature par parcours, en HTTP (`app.get`, `app.post`…) avec `mail::fake` pour les emails.

## Non-objectifs

- 2FA et passkeys (phase 2). La page Sécurité doit être construite pour pouvoir les accueillir, mais sans aucun code 2FA ou passkeys pour l'instant.
- Le générateur de « chisel » du kit (variantes activables). On garde une seule variante : tout activé sauf 2FA et passkeys.
- Le SSR : on ne le change pas, la config existante reste telle quelle.
- La connexion sociale.

## Anti-objectifs

- Un kit qui diverge visuellement ou structurellement du kit officiel au point qu'on ne puisse plus le resynchroniser.
- Des abstractions maison au-dessus du framework (repositories, couche de service) : on utilise directement les briques `laravel::auth`, `passwords`, `verification`.
- Des emails sensibles ou des secrets exposés dans les props Inertia (garder `#[serde(skip)]` sur `password` et `remember_token`).

## Contraintes

- Framework `laravel-rust 0.1.5`. Les API doivent être lues dans la doc installée (`.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh`), en particulier `authentication.md`, `passwords.md`, `verification.md`, `rate-limiting.md`, `inertia.md`, `mail.md` et `testing.md`. Ne jamais deviner une API à partir de Laravel PHP.
- Conventions de `AGENTS.md` : handlers lean et orientés ressource (CRUD), avec un sous-module ciblé quand une action ne rentre pas dans ces verbes.
- Inertia v3 + React 19 + Tailwind 4 + Vite Plus, déjà en place.
- Les mails de réinitialisation et de vérification passent par la queue : en dev, `npm run dev` lance déjà le worker, et le mailer `log` suffit.
- Le framework ne fournit pas d'équivalent à `RequirePassword` : il faut écrire un middleware applicatif (voir plus bas).

## Approches envisagées

1. **Porter le kit officiel (retenue).** On reprend les fichiers de `laravel/react-starter-kit` au commit `5610461b527634fe68793ed6921b3473b38d9d5c` (2026-12-02) : composants `ui/` shadcn, composants applicatifs, layouts, hooks, pages, `lib/utils.ts`, types et CSS. On retire tout ce qui concerne la 2FA et les passkeys, on résout les blocs `/* @chisel-* */` et on remplace Wayfinder. Rendu identique au kit, resynchronisation possible par diff avec le commit d'origine.
2. **Repartir de zéro avec la CLI shadcn.** Écartée : beaucoup plus long, et ça éloigne du rendu familier, ce qui va contre la raison d'être du modèle.

**Remplacement de Wayfinder.** On a choisi un fichier unique `resources/js/routes.ts` qui liste les URLs, plutôt que des URLs en dur dans chaque page. Un renommage se corrige à un seul endroit, sans outil de génération.

## Décisions prises

- Portage du kit officiel au commit indiqué, et `resources/js/routes.ts` à la place de Wayfinder (choix de Maxime).
- La 2FA et les passkeys sont renvoyées en phase 2 (choix de Maxime).
- Interface **en anglais**, avec les textes du kit tels quels, messages côté Rust compris (choix de Maxime). Chaque futur projet traduira au besoin.

## Choix de Claude (à relire)

- **Formatage et lint du front** : on adopte les réglages du kit dans `vite.config.ts` (`printWidth: 80`, tri des classes Tailwind, `resources/js/components/ui/*` exclu du lint et du format, `react({ compiler: true })`) à la place de ceux du projet. Sinon chaque fichier porté s'écarterait du kit et la resynchronisation par diff ne marcherait plus. Les fichiers front actuels (`Welcome.tsx`, `terrain.ts`…) sont reformatés une fois. Les éventuelles options du projet absentes du kit (comme `typeCheck`) sont conservées si `npm run check` passe avec.

- **Page Welcome** : on garde la Welcome actuelle de Laravel for Rust (terrain WebGPU) et on y ajoute les liens Connexion/Inscription, ou Dashboard si l'utilisateur est connecté, comme dans le kit. Raison : c'est l'identité du framework, et le kit n'en fournit qu'une générique.
- **Nommage des pages** : on garde l'arborescence du kit (`pages/auth/login.tsx`, `pages/settings/profile.tsx`, `pages/dashboard.tsx`) pour faciliter les diffs avec le kit. `Welcome.tsx` et `Error.tsx` restent en l'état.
- **Props partagées** : `name`, `status` (déjà présents), `auth.user` (l'utilisateur ou `null`) et `sidebarOpen` (lu depuis le cookie `sidebar_state`, `true` par défaut), comme dans `HandleInertiaRequests` du kit. Les messages de confirmation passent par `inertia::flash` et le hook `use-flash-toast` du kit.
- **Apparence** : comme dans le kit, la préférence est stockée côté client, avec un cookie `appearance` lu au rendu pour éviter le flash de thème. L'équivalent du `HandleAppearance` du kit (passer l'apparence au template `resources/views/app.html`) est à adapter selon ce que permet le template.
- **Confirmation du mot de passe** : un middleware applicatif stocke en session l'horodatage de la dernière confirmation, avec un délai de 3 heures comme dans Laravel. On l'accompagne d'une page `auth/confirm-password` et d'un handler `password_confirmation` (`show` / `store`). Il protège la page Sécurité.
- **Rate limiting** : sur la connexion (par email + IP, comme le kit), l'envoi du lien de réinitialisation, le renvoi du lien de vérification (6/min) et le changement de mot de passe (6/min).
- **Routes** : on reprend les URLs du kit (`/login`, `/register`, `/forgot-password`, `/reset-password/{token}`, `/verify-email`, `/email/verification-notification`, `/user/confirm-password`, `/dashboard`, `/settings` → `/settings/profile`, `/settings/security`, `/settings/password`, `/settings/appearance`, `/logout`). Le lien de vérification suit le format imposé par le framework.
- **Organisation serveur** : `src/http/handlers/auth/` (session, registration, password_reset, email_verification, password_confirmation), `src/http/handlers/settings/` (profile, security/password, appearance) et `dashboard.rs`. Les tests sont dans `tests/auth/…` et `tests/settings/…`, ou dans des fichiers plats équivalents selon ce que permet `cargo test`.
- **`User`** : ajout de `MustVerifyEmail` et de `impl From<&User> for Address`, conformément à la doc.
- **Seeder** : un utilisateur de test (`test@example.com` / `password`), comme le `DatabaseSeeder` du kit.

## Laissé au builder

- Le découpage exact des modules et des fonctions, dans le respect des conventions ci-dessus.
- Les versions exactes des dépendances npm. On part de celles du kit, en vérifiant qu'elles sont compatibles avec ce qui est installé.
- L'ordre d'implémentation et la granularité des commits.
- L'adaptation des pages du kit aux éventuelles différences de props ou d'API d'Inertia v3 entre le kit et ce projet.

## Critères de réussite

- `cargo test`, `cargo clippy --all-targets`, `npm run types:check`, `npm run check` et `npm run build` passent.
- Le parcours complet fonctionne en local : inscription → email de vérification (dans les logs) → vérification → dashboard → modification du profil → changement du mot de passe → déconnexion → mot de passe oublié → réinitialisation → connexion.
- Visuellement, on ne distingue pas le résultat du kit officiel sur ces écrans.
