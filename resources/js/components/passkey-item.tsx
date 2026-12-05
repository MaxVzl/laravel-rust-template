import { KeyIcon, TrashIcon } from '@phosphor-icons/react';
import { useState } from 'react';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    Dialog,
    DialogClose,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogTitle,
    DialogTrigger,
} from '@/components/ui/dialog';
import {
    Item,
    ItemActions,
    ItemContent,
    ItemDescription,
    ItemMedia,
    ItemTitle,
} from '@/components/ui/item';
import type { Passkey } from '@/types/auth';

type Props = {
    passkey: Passkey;
    onDelete: (id: number, onError: () => void) => void;
};

export default function PasskeyItem({ passkey, onDelete }: Props) {
    const [isDeleting, setIsDeleting] = useState(false);

    const handleDelete = () => {
        setIsDeleting(true);
        onDelete(passkey.id, () => setIsDeleting(false));
    };

    return (
        <Item>
            <ItemMedia variant="icon">
                <KeyIcon />
            </ItemMedia>
            <ItemContent>
                <ItemTitle>
                    {passkey.name}
                    {passkey.authenticator && (
                        <Badge variant="outline">{passkey.authenticator}</Badge>
                    )}
                </ItemTitle>
                <ItemDescription>
                    Added {passkey.created_at_diff}
                    {passkey.last_used_at_diff && (
                        <>
                            <span className="mx-1 text-muted-foreground/50">
                                /
                            </span>
                            Last used {passkey.last_used_at_diff}
                        </>
                    )}
                </ItemDescription>
            </ItemContent>

            <ItemActions>
                <Dialog>
                    <DialogTrigger
                        render={
                            <Button
                                variant="ghost"
                                size="sm"
                                className="text-destructive hover:bg-destructive/10 hover:text-destructive"
                            />
                        }
                    >
                        <TrashIcon />
                        <span className="sr-only">Remove</span>
                    </DialogTrigger>
                    <DialogContent>
                        <DialogTitle>Remove passkey</DialogTitle>
                        <DialogDescription>
                            Are you sure you want to remove the "{passkey.name}"
                            passkey? You will no longer be able to use it to
                            sign in.
                        </DialogDescription>
                        <DialogFooter className="gap-2">
                            <DialogClose
                                render={<Button variant="secondary" />}
                            >
                                Cancel
                            </DialogClose>
                            <Button
                                variant="destructive"
                                onClick={handleDelete}
                                disabled={isDeleting}
                            >
                                {isDeleting ? 'Removing...' : 'Remove passkey'}
                            </Button>
                        </DialogFooter>
                    </DialogContent>
                </Dialog>
            </ItemActions>
        </Item>
    );
}
