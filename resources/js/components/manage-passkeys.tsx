import { router } from '@inertiajs/react';
import { KeyIcon } from '@phosphor-icons/react';
import { Fragment } from 'react';
import Heading from '@/components/heading';
import PasskeyItem from '@/components/passkey-item';
import PasskeyRegistration from '@/components/passkey-register';
import {
    Empty,
    EmptyDescription,
    EmptyHeader,
    EmptyMedia,
    EmptyTitle,
} from '@/components/ui/empty';
import { ItemGroup, ItemSeparator } from '@/components/ui/item';
import type { Passkey } from '@/types/auth';
import { routes } from '@/routes';

export type Props = {
    canManagePasskeys?: boolean;
    passkeys?: Passkey[];
};

const EmptyState = () => {
    return (
        <Empty className="border">
            <EmptyHeader>
                <EmptyMedia variant="icon">
                    <KeyIcon />
                </EmptyMedia>
                <EmptyTitle>No passkeys yet</EmptyTitle>
                <EmptyDescription>
                    Add a passkey to sign in without a password
                </EmptyDescription>
            </EmptyHeader>
        </Empty>
    );
};

export default function ManagePasskeys(props: Props) {
    const passkeys = props.passkeys ?? [];

    const handleDelete = (id: number, onError: () => void) => {
        router.delete(routes.passkeys.destroy(id), {
            preserveScroll: true,
            onError,
        });
    };

    const handleRegisterSuccess = () => {
        router.reload();
    };

    if (!(props.canManagePasskeys ?? false)) {
        return null;
    }

    return (
        <div className="flex flex-col gap-6">
            <Heading
                variant="small"
                title="Passkeys"
                description="Manage your passkeys for passwordless sign-in"
            />

            {passkeys.length > 0 ? (
                <ItemGroup className="gap-0 border">
                    {passkeys.map((passkey, index) => (
                        <Fragment key={passkey.id}>
                            {index > 0 && <ItemSeparator className="my-0" />}
                            <PasskeyItem
                                passkey={passkey}
                                onDelete={handleDelete}
                            />
                        </Fragment>
                    ))}
                </ItemGroup>
            ) : (
                <EmptyState />
            )}

            <PasskeyRegistration onSuccess={handleRegisterSuccess} />
        </div>
    );
}
