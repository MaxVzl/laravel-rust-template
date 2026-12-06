import { clock, draw, frameLoop, init, surface } from 'vgpu';

import shader from './terrain.wgsl';

const COLUMNS = 560;
const ROWS = 320;
const INTRO_SECONDS = 2.4;

export async function renderTerrain(
    canvas: HTMLCanvasElement,
): Promise<() => void> {
    const gpu = await init();

    try {
        const output = surface(gpu, canvas, {
            dpr: [1, 2],
            clearColor: [0, 0, 0, 0],
        });

        const terrain = draw(gpu, {
            shader,
            vertices: 6,
            instances: COLUMNS * ROWS,
            blend: {
                color: { src: 'one', dst: 'one-minus-src-alpha' },
                alpha: { src: 'one', dst: 'one-minus-src-alpha' },
            },
        });
        // Additive blending makes overlapping dots glow like lava in dark mode.
        const lava = draw(gpu, {
            shader,
            vertices: 6,
            instances: COLUMNS * ROWS,
            blend: 'additive',
        });

        await Promise.all([terrain.compile(output), lava.compile(output)]);

        const reducedMotion = window.matchMedia(
            '(prefers-reduced-motion: reduce)',
        ).matches;
        const time = clock(gpu);

        frameLoop(gpu, (frame) => {
            const dark = document.documentElement.classList.contains('dark');
            const pass = dark ? lava : terrain;

            pass.set({
                params: {
                    resolution: output.size,
                    time: reducedMotion ? 0 : time.time,
                    intro: reducedMotion
                        ? 1
                        : 1 - (1 - Math.min(1, time.time / INTRO_SECONDS)) ** 3,
                    pixelRatio: output.dpr,
                    aspect: output.size[0] / output.size[1],
                    columns: COLUMNS,
                    rows: ROWS,
                    dark: dark ? 1 : 0,
                },
            });
            frame.pass(output, pass);
        });

        return () => gpu.dispose();
    } catch (error) {
        gpu.dispose();
        throw error;
    }
}
