# Welcome page dark mode — design

## Intent

The welcome page ignores the app's appearance setting and always renders on white. In dark mode it should have its own mood — molten lava on black — rather than an inverted copy of the light page.

## Goals / non-goals

- Dark mode follows the existing `dark` class on `<html>` (cookie + system preference), live, without reload.
- Light mode stays exactly as it is.
- Non-goal: a theme toggle on the welcome page, or a second renderer.

## Approaches

- **A. Same terrain, lava mode in the shader (picked).** A `dark` uniform swaps the palette (deep red valleys → orange slopes → white-hot crests, with a slow heat flicker) and the dark pass blends additively so dense dots glow. Warm black page with a CSS ember glow from the bottom.
- B. Shader untouched, CSS-only mood (black background, gradients, `mix-blend-mode`). Cheap but the dots stay dull ember; reads as a backdrop, not molten.
- C. Separate full-screen lava shader for dark mode. Most dramatic, but two renderers to maintain and a page that no longer relates to the light one.

## Design

- `terrain.wgsl`: `Params.dark` (0 or 1) mixes between the current palette and a lava palette; dark alpha is scaled down to compensate for additive blending.
- `terrain.ts`: compile two draws from the same shader (`alpha` and `additive` blend) and pick one per frame from `document.documentElement.classList.contains('dark')`.
- `Welcome.tsx`: warm-black `dark:` background, an ember radial glow, `sky.webp` hidden in dark (the glow is the no-WebGPU fallback), logo inverted.
