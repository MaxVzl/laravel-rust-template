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
    confirmPassword: '/user/confirm-password',
    profile: '/settings/profile',
    security: '/settings/security',
    userPassword: '/settings/password',
    appearance: '/settings/appearance',
} as const;
