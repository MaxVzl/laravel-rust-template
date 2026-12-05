import { Head } from '@inertiajs/react';
import { Card } from '@/components/ui/card';
import { cn } from '@/lib/utils';
import { PlaceholderPattern } from '@/components/ui/placeholder-pattern';
import { routes } from '@/routes';

function PlaceholderCard({ className }: { className?: string }) {
    return (
        <Card className={cn('relative p-0', className)}>
            <PlaceholderPattern className="absolute inset-0 size-full stroke-foreground/20" />
        </Card>
    );
}

export default function Dashboard() {
    return (
        <>
            <Head title="Dashboard" />
            <div className="flex h-full flex-1 flex-col gap-4 overflow-x-auto p-4">
                <div className="grid auto-rows-min gap-4 md:grid-cols-3">
                    <PlaceholderCard className="aspect-video" />
                    <PlaceholderCard className="aspect-video" />
                    <PlaceholderCard className="aspect-video" />
                </div>
                <PlaceholderCard className="min-h-[100vh] flex-1 md:min-h-min" />
            </div>
        </>
    );
}

Dashboard.layout = {
    breadcrumbs: [
        {
            title: 'Dashboard',
            href: routes.dashboard,
        },
    ],
};
