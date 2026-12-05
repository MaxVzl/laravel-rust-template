# Lyra everywhere — design

Branch `fix/lyra-everywhere`, based on PR #6 (`chore/update-shadcn`, not merged yet).
PR title: `fix: apply the Lyra style across the app`.

## Intent

PR #6 regenerated `components/ui/*` with the `base-lyra` style, but the application
components inherited from the Laravel starter kit still carry the old "new-york"
look: rounded containers, shadows, hard-coded `neutral`/`zinc`/`red`/hex colours,
hand-made boxes instead of shadcn components, and form markup that does not use
Lyra's field primitives. The goal is that no screen looks like the old style any more.

## Goals

- Shapes: square everywhere except what Lyra itself keeps round (avatars, dots).
- Colours: only theme tokens (`muted`, `muted-foreground`, `destructive`, `border`,
  `sidebar-*`…), so light and dark both follow the theme.
- Components: shadcn components instead of hand-styled `div`s.
- Typography and spacing aligned on the official `base-lyra` blocks
  (`login-03`, `sidebar-07`, `dashboard-01`), including forms built with `Field`.

## Non-goals / anti-goals

- No change to behaviour: routes, Inertia forms, `data-test` attributes, 2FA and
  passkey flows stay identical. Rust tests must not need changes.
- No hand edits in `components/ui/*`; add or regenerate them with the shadcn CLI only.
- The Welcome page (`pages/Welcome.tsx`, framework identity + WebGPU terrain) is left as is.
- Failure even if it "works": a page crashes under Base UI (group parts outside
  their group), Log out stops working, or dark mode regresses.

## Approaches considered

1. **Per-component rework using the Lyra blocks as reference** — chosen. Targeted
   diff, keeps all logic and test hooks.
2. Import the shadcn blocks and re-wire Inertia into them — most faithful pixel-wise,
   but rewrites working files (sidebar, nav-user, auth layouts) and risks behaviour
   regressions. Rejected.
3. Global CSS only (`--radius: 0`, smaller base font) — cheap but leaves hard-coded
   colours and hand-made boxes. Rejected as the approach; `--radius: 0` is kept as a
   safety net inside approach 1 (`rounded-full` does not depend on `--radius` in
   Tailwind v4, so avatars stay round).

## Design

### Theme (`resources/css/app.css`, `resources/views/app.html`)
- One theme block: drop the starter-kit `@theme` (duplicate `--color-*`, old
  `--radius-*`, Instrument `--font-sans`/`--font-serif`); keep shadcn's `@theme inline`.
- `--radius: 0` in `:root`.
- Remove the unused Instrument Sans/Serif `<link>` from `app.html`.

### Components to add with the CLI
`field`, `item`, `empty` (`npx shadcn@latest add …`, style `base-lyra`).

### Replacements
| Where | Change |
|---|---|
| `pages/dashboard.tsx`, `app-content.tsx` | placeholder tiles become `Card`s; drop `rounded-xl`; pattern stroke via `stroke-foreground/…` |
| `layouts/auth/auth-card-layout.tsx` | `Card` without `rounded-xl`, header/content spacing as `login-03` |
| `layouts/auth/auth-split-layout.tsx`, `auth-simple-layout.tsx`, `app-logo.tsx` | tokens instead of `zinc-900`/`text-black`/`text-white` |
| `delete-user.tsx` | `Alert variant="destructive"` |
| `manage-passkeys.tsx`, `passkey-item.tsx` | `ItemGroup`/`Item` list, `Empty` state, `Badge` for authenticator |
| `passkey-register.tsx`, `two-factor-*.tsx` | square boxes, tokens, no shadow; QR keeps a white background (scannability) |
| `user-info.tsx`, `app-header.tsx`, `nav-user.tsx` | `AvatarFallback` default styles, no `rounded-lg` override on the menu, header buttons via `Button`, tokens for active/breadcrumb |
| `appearance-tabs.tsx` | `ToggleGroup` |
| `input-error.tsx`, `verify-email.tsx`, `text-link.tsx`, `nav-footer.tsx` | `text-destructive`, `muted-foreground`, `decoration-border` |
| `pages/Error.tsx` | tokens instead of hex |
| `app.tsx` | Inertia progress colour from a token |
| auth + settings forms | `FieldGroup` / `Field` / `FieldLabel` / `FieldDescription` / `FieldError`-style layout as in `login-03`; `Heading` sizes aligned |

### Left to the builder
Exact spacing values per screen (follow the blocks), whether `InputError` becomes a
thin wrapper over `FieldError`, and fixing the `block w-full` override on the
Settings menu item if it misaligns under Base UI.

## Verification
`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
`npm run types:check`, `npm run check`, `npm run build`; then Playwright screenshots,
light and dark, of: login, register, forgot password, dashboard (sidebar expanded and
collapsed), user menu + Log out, every settings page (2FA modal, recovery codes,
passkeys), delete account dialog, a toast.
