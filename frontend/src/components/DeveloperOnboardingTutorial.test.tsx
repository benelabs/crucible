import { describe, it, expect, beforeEach } from 'vitest';
import { render, screen, fireEvent } from '@testing-library/react';
import { DeveloperOnboardingTutorial } from './DeveloperOnboardingTutorial';

describe('DeveloperOnboardingTutorial', () => {
  beforeEach(() => {
    render(<DeveloperOnboardingTutorial />);
  });

  it('renders the onboarding tutorial component', () => {
    expect(screen.getByTestId('onboarding-tutorial')).toBeInTheDocument();
    expect(screen.getByText('Developer Onboarding')).toBeInTheDocument();
    expect(screen.getByText('Master the Crucible toolchain in minutes')).toBeInTheDocument();
  });

  it('displays the first step by default', () => {
    const activeStepTitle = screen.getAllByText('Welcome to Crucible');
    expect(activeStepTitle.length).toBeGreaterThan(0);
    expect(screen.getByText(/Crucible is your comprehensive developer portal/i)).toBeInTheDocument();
  });

  it('navigates to the next step when Next is clicked', () => {
    const nextBtn = screen.getByText(/Next/i);
    fireEvent.click(nextBtn);
    
    // Should be on 'Compiling Contracts'
    const activeStepTitle = screen.getAllByText('Compiling Contracts');
    expect(activeStepTitle.length).toBeGreaterThan(0);
    expect(screen.getByText(/The Crucible Compiler Service allows you to compile/i)).toBeInTheDocument();
  });

  it('disables the Previous button on the first step', () => {
    const prevBtn = screen.getByText(/Previous/i);
    expect(prevBtn).toBeDisabled();
  });

  it('enables the Previous button on subsequent steps', () => {
    const nextBtn = screen.getByText(/Next/i);
    fireEvent.click(nextBtn);
    
    const prevBtn = screen.getByText(/Previous/i);
    expect(prevBtn).not.toBeDisabled();
  });

  it('navigates to the previous step when Previous is clicked', () => {
    const nextBtn = screen.getByText(/Next/i);
    fireEvent.click(nextBtn); // Go to step 2
    
    const prevBtn = screen.getByText(/Previous/i);
    fireEvent.click(prevBtn); // Go back to step 1
    
    expect(screen.getByText(/Crucible is your comprehensive developer portal/i)).toBeInTheDocument();
  });

  it('shows Finish Tutorial button on the last step', () => {
    const nextBtn = screen.getByText(/Next/i);
    fireEvent.click(nextBtn); // To step 2
    fireEvent.click(nextBtn); // To step 3
    fireEvent.click(nextBtn); // To step 4 (last)
    
    expect(screen.getByText(/Finish Tutorial/i)).toBeInTheDocument();
  });

  it('allows jumping to a step by clicking the sidebar item', () => {
    const step3 = screen.getByTestId('step-gas');
    fireEvent.click(step3);
    
    expect(screen.getByText(/Deploying and invoking contracts requires fees/i)).toBeInTheDocument();
  });

  it('marks step as completed when clicking Next', () => {
    // Click next to move past step 1
    fireEvent.click(screen.getByText(/Next/i));
    
    // Sidebar item for step 1 should have 'completed' class
    const step1 = screen.getByTestId('step-welcome');
    expect(step1.className).toContain('completed');
  });

  it('marks final step as completed when clicking Finish', () => {
    // Navigate to end
    fireEvent.click(screen.getByText(/Next/i));
    fireEvent.click(screen.getByText(/Next/i));
    fireEvent.click(screen.getByText(/Next/i));
    
    const finishBtn = screen.getByText(/Finish Tutorial/i);
    fireEvent.click(finishBtn);
    
    const step4 = screen.getByTestId('step-complete');
    expect(step4.className).toContain('completed');

    // Click finish again to hit the already-included branch
    fireEvent.click(finishBtn);
    expect(step4.className).toContain('completed');
  });

  it('does not duplicate completed step when next is clicked again', () => {
    const nextBtn = screen.getByText(/Next/i);
    fireEvent.click(nextBtn); // Step 1 completed
    
    const prevBtn = screen.getByText(/Previous/i);
    fireEvent.click(prevBtn); // Go back to Step 1
    
    const nextBtnAgain = screen.getByText(/Next/i);
    fireEvent.click(nextBtnAgain); // Click next on Step 1 again
    
    const step1 = screen.getByTestId('step-welcome');
    expect(step1.className).toContain('completed');
  });
});

describe('DeveloperOnboardingTutorial persistence', () => {
  const STORAGE_KEY = 'crucible.onboarding.progress';

  it('restores the current step after a reload', () => {
    const first = render(<DeveloperOnboardingTutorial />);
    fireEvent.click(screen.getByText(/Next/i));
    fireEvent.click(screen.getByText(/Next/i));
    expect(screen.getByTestId('step-gas')).toHaveClass('active');
    first.unmount();

    render(<DeveloperOnboardingTutorial />);

    expect(screen.getByTestId('step-gas')).toHaveClass('active');
    expect(screen.getByTestId('step-welcome')).toHaveClass('completed');
    expect(screen.getByText(/Deploying and invoking contracts requires fees/i)).toBeInTheDocument();
  });

  it('writes a versioned record to localStorage', () => {
    render(<DeveloperOnboardingTutorial />);
    fireEvent.click(screen.getByText(/Next/i));

    const stored = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? 'null');
    expect(stored).toEqual({
      version: 1,
      data: { activeStepIndex: 1, completedSteps: ['welcome'] },
    });
  });

  it('falls back to step one when the stored JSON is corrupt', () => {
    localStorage.setItem(STORAGE_KEY, '{not valid json');
    render(<DeveloperOnboardingTutorial />);
    expect(screen.getByTestId('step-welcome')).toHaveClass('active');
    expect(screen.getByTestId('step-welcome')).not.toHaveClass('completed');
  });

  it('falls back to step one when the stored version does not match', () => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ version: 99, data: { activeStepIndex: 2, completedSteps: ['welcome'] } }));
    render(<DeveloperOnboardingTutorial />);
    expect(screen.getByTestId('step-welcome')).toHaveClass('active');
    expect(screen.getByTestId('step-compiler')).not.toHaveClass('completed');
  });

  it('falls back to step one when the stored payload fails validation', () => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ version: 1, data: { activeStepIndex: 42, completedSteps: [] } }));
    render(<DeveloperOnboardingTutorial />);
    expect(screen.getByTestId('step-welcome')).toHaveClass('active');
  });

  it('falls back to step one when completed step ids are unknown', () => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ version: 1, data: { activeStepIndex: 1, completedSteps: ['bogus'] } }));
    render(<DeveloperOnboardingTutorial />);
    expect(screen.getByTestId('step-welcome')).toHaveClass('active');
  });

  it('asks for confirmation before restarting and keeps progress on cancel', () => {
    render(<DeveloperOnboardingTutorial />);
    fireEvent.click(screen.getByText(/Next/i));
    fireEvent.click(screen.getByTestId('restart-tutorial'));

    expect(screen.getByTestId('restart-confirm')).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('restart-confirm-no'));

    expect(screen.queryByTestId('restart-confirm')).not.toBeInTheDocument();
    expect(screen.getByTestId('step-compiler')).toHaveClass('active');
    expect(localStorage.getItem(STORAGE_KEY)).not.toBeNull();
  });

  it('reset returns to step one and clears the persisted record', () => {
    render(<DeveloperOnboardingTutorial />);
    fireEvent.click(screen.getByText(/Next/i));
    fireEvent.click(screen.getByText(/Next/i));
    expect(localStorage.getItem(STORAGE_KEY)).not.toBeNull();

    fireEvent.click(screen.getByTestId('restart-tutorial'));
    fireEvent.click(screen.getByTestId('restart-confirm-yes'));

    expect(screen.getByTestId('step-welcome')).toHaveClass('active');
    expect(screen.getByTestId('step-welcome')).not.toHaveClass('completed');
    expect(screen.getByTestId('step-compiler')).not.toHaveClass('completed');
    expect(localStorage.getItem(STORAGE_KEY)).toBeNull();
  });

  it('a reset is not undone by a reload', () => {
    const first = render(<DeveloperOnboardingTutorial />);
    fireEvent.click(screen.getByText(/Next/i));
    fireEvent.click(screen.getByTestId('restart-tutorial'));
    fireEvent.click(screen.getByTestId('restart-confirm-yes'));
    first.unmount();

    render(<DeveloperOnboardingTutorial />);
    expect(screen.getByTestId('step-welcome')).toHaveClass('active');
  });
});
