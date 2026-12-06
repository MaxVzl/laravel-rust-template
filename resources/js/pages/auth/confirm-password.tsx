import { Form, Head } from '@inertiajs/react';
import InputError from '@/components/input-error';
import PasskeyVerify from '@/components/passkey-verify';
import PasswordInput from '@/components/password-input';
import { Button } from '@/components/ui/button';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Spinner } from '@/components/ui/spinner';
import { routes } from '@/routes';

type Props = {
    hasPasskeys: boolean;
};

export default function ConfirmPassword({ hasPasskeys }: Props) {
    return (
        <>
            <Head title="Confirm password" />

            {hasPasskeys && (
                <PasskeyVerify
                    routes={{
                        options: {
                            url: routes.passkeys.confirmOptions,
                            method: 'get',
                        },
                        submit: {
                            url: routes.passkeys.confirm,
                            method: 'post',
                        },
                    }}
                    label="Confirm with passkey"
                    loadingLabel="Confirming..."
                    separator="Or confirm with password"
                />
            )}

            <Form
                action={routes.confirmPassword}
                method="post"
                resetOnSuccess={['password']}
            >
                {({ processing, errors }) => (
                    <FieldGroup>
                        <Field data-invalid={!!errors.password}>
                            <FieldLabel htmlFor="password">Password</FieldLabel>
                            <PasswordInput
                                aria-invalid={!!errors.password}
                                id="password"
                                name="password"
                                placeholder="Password"
                                autoComplete="current-password"
                                autoFocus
                            />

                            <InputError message={errors.password} />
                        </Field>

                        <Button
                            type="submit"
                            className="w-full"
                            disabled={processing}
                            data-test="confirm-password-button"
                        >
                            {processing && <Spinner />}
                            Confirm password
                        </Button>
                    </FieldGroup>
                )}
            </Form>
        </>
    );
}

ConfirmPassword.layout = {
    title: 'Confirm password',
    description:
        'This is a secure area of the application. Please confirm your password before continuing.',
};
