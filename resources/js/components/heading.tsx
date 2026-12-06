import { cn } from '@/lib/utils';

export default function Heading({
    title,
    description,
    variant = 'default',
}: {
    title: string;
    description?: string;
    variant?: 'default' | 'small';
}) {
    return (
        <header
            className={cn(
                'flex flex-col gap-0.5',
                variant === 'default' && 'mb-8',
            )}
        >
            <h2
                className={
                    variant === 'small'
                        ? 'font-heading text-sm font-medium'
                        : 'font-heading text-lg font-medium'
                }
            >
                {title}
            </h2>
            {description && (
                <p className="text-xs/relaxed text-muted-foreground">
                    {description}
                </p>
            )}
        </header>
    );
}
