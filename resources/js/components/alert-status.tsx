import { CheckCircleIcon } from '@phosphor-icons/react';
import { Alert, AlertDescription } from '@/components/ui/alert';

export default function AlertStatus({ message }: { message: string }) {
    return (
        <Alert>
            <CheckCircleIcon />
            <AlertDescription>{message}</AlertDescription>
        </Alert>
    );
}
