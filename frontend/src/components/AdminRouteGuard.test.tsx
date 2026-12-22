import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { AdminRouteGuard, canAccessAdmin } from './AdminRouteGuard';

describe('AdminRouteGuard', () => {
  it('requires both authentication and the admin role', () => {
    expect(canAccessAdmin(null)).toBe(false);
    expect(canAccessAdmin({ authenticated: false, role: 'admin' })).toBe(false);
    expect(canAccessAdmin({ authenticated: true, role: 'member' })).toBe(false);
    expect(canAccessAdmin({ authenticated: true, role: 'admin' })).toBe(true);
  });

  it('does not render privileged content for unauthorized users', () => {
    render(<AdminRouteGuard user={null}><div data-testid="secret">secret</div></AdminRouteGuard>);
    expect(screen.getByTestId('admin-route-denied')).toBeInTheDocument();
    expect(screen.queryByTestId('secret')).not.toBeInTheDocument();
  });

  it('renders privileged content for an authenticated admin', () => {
    render(<AdminRouteGuard user={{ authenticated: true, role: 'admin' }}><div data-testid="secret">secret</div></AdminRouteGuard>);
    expect(screen.getByTestId('secret')).toBeInTheDocument();
  });
});

