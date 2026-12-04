import type { HTMLAttributes } from 'react';
import { FieldError } from '@/components/ui/field';

export default function InputError({
    message,
    ...props
}: HTMLAttributes<HTMLDivElement> & { message?: string }) {
    return message ? <FieldError {...props}>{message}</FieldError> : null;
}
