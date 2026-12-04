// Components
import { Form, Head } from '@inertiajs/react';
import AlertStatus from '@/components/alert-status';
import { Alert, AlertDescription } from '@/components/ui/alert';
import TextLink from '@/components/text-link';
import { Button } from '@/components/ui/button';
import { Spinner } from '@/components/ui/spinner';
import { routes } from '@/routes';

export default function VerifyEmail({ status }: { status?: string }) {
    return (
        <>
            <Head title="Email verification" />

            {status === 'verification-link-sent' && (
                <AlertStatus message="A new verification link has been sent to the email address you provided during registration." />
            )}

            {status && status !== 'verification-link-sent' && (
                <Alert variant="destructive">
                    <AlertDescription>{status}</AlertDescription>
                </Alert>
            )}

            <Form
                action={routes.verification.send}
                method="post"
                className="space-y-6 text-center"
            >
                {({ processing }) => (
                    <>
                        <Button disabled={processing} variant="secondary">
                            {processing && <Spinner />}
                            Resend verification email
                        </Button>

                        <TextLink
                            href={routes.logout}
                            method="post"
                            as="button"
                            className="mx-auto block text-sm"
                        >
                            Log out
                        </TextLink>
                    </>
                )}
            </Form>
        </>
    );
}

VerifyEmail.layout = {
    title: 'Email verification',
    description:
        'Please verify your email address by clicking on the link we just emailed to you.',
};
