import { Form, Head } from '@inertiajs/react';
import { CircleNotchIcon } from '@phosphor-icons/react';
import AlertStatus from '@/components/alert-status';
import InputError from '@/components/input-error';
import TextLink from '@/components/text-link';
import { Button } from '@/components/ui/button';
import {
    Field,
    FieldDescription,
    FieldGroup,
    FieldLabel,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { routes } from '@/routes';

export default function ForgotPassword({ status }: { status?: string }) {
    return (
        <>
            <Head title="Forgot password" />

            <FieldGroup>
                {status && <AlertStatus message={status} />}

                <Form action={routes.password.email} method="post">
                    {({ processing, errors }) => (
                        <FieldGroup>
                            <Field data-invalid={!!errors.email}>
                                <FieldLabel htmlFor="email">
                                    Email address
                                </FieldLabel>
                                <Input
                                    aria-invalid={!!errors.email}
                                    id="email"
                                    type="email"
                                    name="email"
                                    autoComplete="off"
                                    autoFocus
                                    placeholder="email@example.com"
                                />
                                <InputError message={errors.email} />
                            </Field>

                            <Button
                                type="submit"
                                className="w-full"
                                disabled={processing}
                                data-test="email-password-reset-link-button"
                            >
                                {processing && (
                                    <CircleNotchIcon className="animate-spin" />
                                )}
                                Email password reset link
                            </Button>
                        </FieldGroup>
                    )}
                </Form>

                <FieldDescription className="text-center">
                    Or, return to{' '}
                    <TextLink href={routes.login}>log in</TextLink>
                </FieldDescription>
            </FieldGroup>
        </>
    );
}

ForgotPassword.layout = {
    title: 'Forgot password',
    description: 'Enter your email to receive a password reset link',
};
