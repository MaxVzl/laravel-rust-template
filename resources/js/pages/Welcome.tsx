import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

import laravel from '../../images/laravel.svg';
import sky from '../../images/sky.webp';
import { Button } from '@/components/ui/button';
import { routes } from '@/routes';

interface Props {
    laravelVersion: string;
}

const docs = 'https://laravel.com/rust/docs';

export default function Welcome({ laravelVersion }: Props) {
    const { auth } = usePage().props;

    return (
        <>
            <div className="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white text-[#706f6c] dark:bg-[#0b0605] dark:text-zinc-400">
                <Terrain />

                <header className="absolute inset-x-0 top-0 z-10 flex justify-end p-6">
                    <nav className="flex items-center gap-4">
                        {auth.user ? (
                            <Button
                                variant="outline"
                                nativeButton={false}
                                render={<Link href={routes.dashboard} />}
                            >
                                Dashboard
                            </Button>
                        ) : (
                            <>
                                <Button
                                    variant="ghost"
                                    nativeButton={false}
                                    render={<Link href={routes.login} />}
                                >
                                    Log in
                                </Button>
                                <Button
                                    variant="outline"
                                    nativeButton={false}
                                    render={<Link href={routes.register} />}
                                >
                                    Register
                                </Button>
                            </>
                        )}
                    </nav>
                </header>

                <footer className="absolute inset-x-0 bottom-6 flex items-center justify-center gap-4">
                    <img
                        src={laravel}
                        alt="Laravel"
                        title={`Laravel for Rust v${laravelVersion}`}
                        className="h-6 w-auto opacity-65 dark:invert"
                    />
                    <a
                        href={docs}
                        target="_blank"
                        className="text-[11px] font-medium text-zinc-400 underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500"
                    >
                        Documentation
                    </a>
                </footer>
            </div>
        </>
    );
}

/** Draws the WebGPU terrain, keeping the sky image for browsers without WebGPU. */
function Terrain() {
    const canvas = useRef<HTMLCanvasElement>(null);
    const [rendering, setRendering] = useState(false);

    useEffect(() => {
        let stop: (() => void) | undefined;
        let cancelled = false;

        import('../welcome/terrain')
            .then(({ renderTerrain }) => {
                if (cancelled || !canvas.current) return;
                return renderTerrain(canvas.current);
            })
            .then((dispose) => {
                if (!dispose) return;
                if (cancelled) return dispose();
                stop = dispose;
                setRendering(true);
            })
            .catch(() => undefined);

        return () => {
            cancelled = true;
            stop?.();
        };
    }, []);

    return (
        <>
            {!rendering && (
                <div
                    className="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20 dark:hidden"
                    style={{ backgroundImage: `url(${sky})` }}
                />
            )}
            <div className="absolute inset-0 hidden bg-[radial-gradient(ellipse_80%_60%_at_50%_110%,rgb(245_48_3/0.28),rgb(140_20_5/0.08)_55%,transparent_80%)] dark:block" />
            <canvas
                ref={canvas}
                aria-hidden
                className="pointer-events-none absolute inset-0 size-full"
            />
        </>
    );
}
