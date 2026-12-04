export const routes = {
    home: '/',
    dashboard: '/dashboard',
    login: '/login',
    logout: '/logout',
    register: '/register',
    password: {
        request: '/forgot-password',
        email: '/forgot-password',
        reset: '/reset-password',
    },
    verification: {
        notice: '/verify-email',
        send: '/email/verification-notification',
    },
    twoFactor: {
        enable: '/user/two-factor-authentication',
        confirm: '/user/confirmed-two-factor-authentication',
        qrCode: '/user/two-factor-qr-code',
        secretKey: '/user/two-factor-secret-key',
        recoveryCodes: '/user/two-factor-recovery-codes',
        challenge: '/two-factor-challenge',
    },
    confirmPassword: '/user/confirm-password',
    profile: '/settings/profile',
    security: '/settings/security',
    userPassword: '/settings/password',
    appearance: '/settings/appearance',
} as const;
