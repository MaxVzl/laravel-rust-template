import type { Icon } from '@phosphor-icons/react';
import { MonitorIcon, MoonIcon, SunIcon } from '@phosphor-icons/react';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';
import type { Appearance } from '@/hooks/use-appearance';
import { useAppearance } from '@/hooks/use-appearance';

const tabs: { value: Appearance; icon: Icon; label: string }[] = [
    { value: 'light', icon: SunIcon, label: 'Light' },
    { value: 'dark', icon: MoonIcon, label: 'Dark' },
    { value: 'system', icon: MonitorIcon, label: 'System' },
];

export default function AppearanceToggleTab({
    className,
}: {
    className?: string;
}) {
    const { appearance, updateAppearance } = useAppearance();

    return (
        <ToggleGroup
            variant="outline"
            spacing={0}
            value={[appearance]}
            onValueChange={(value) => {
                const [selected] = value as Appearance[];

                if (selected) {
                    updateAppearance(selected);
                }
            }}
            className={className}
        >
            {tabs.map(({ value, icon: Icon, label }) => (
                <ToggleGroupItem key={value} value={value} aria-label={label}>
                    <Icon />
                    {label}
                </ToggleGroupItem>
            ))}
        </ToggleGroup>
    );
}
