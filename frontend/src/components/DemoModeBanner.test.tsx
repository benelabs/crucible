import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { DemoModeBanner } from './DemoModeBanner';

describe('DemoModeBanner', () => {
  it('renders nothing when demo mode is off (the default in tests)', () => {
    render(<DemoModeBanner />);
    expect(screen.queryByTestId('demo-mode-badge')).not.toBeInTheDocument();
  });
});
