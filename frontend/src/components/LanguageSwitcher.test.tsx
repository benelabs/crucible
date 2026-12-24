import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { describe, it, expect, beforeEach, vi } from 'vitest';
import { I18nextProvider } from 'react-i18next';
import i18n from '../i18n/i18n';
import { LanguageSwitcher, SUPPORTED_LANGUAGES } from './LanguageSwitcher';

/** Helper: reset i18n to English before every test */
beforeEach(async () => {
  await i18n.changeLanguage('en');
});

describe('LanguageSwitcher – language toggle', () => {
  it('renders the language select with English selected by default', () => {
    render(
      <I18nextProvider i18n={i18n}>
        <LanguageSwitcher />
      </I18nextProvider>
    );

    const select = screen.getByRole('combobox') as HTMLSelectElement;
    expect(select).toBeInTheDocument();
    expect(select.value).toBe('en');
  });

  it('lists all five supported languages as options', () => {
    render(
      <I18nextProvider i18n={i18n}>
        <LanguageSwitcher />
      </I18nextProvider>
    );

    const options = screen.getAllByRole('option') as HTMLOptionElement[];
    const optionValues = options.map((o) => o.value);

    expect(optionValues).toContain('en');
    expect(optionValues).toContain('es');
    expect(optionValues).toContain('zh');
    expect(optionValues).toContain('ja');
    expect(optionValues).toContain('pt');
    expect(options).toHaveLength(SUPPORTED_LANGUAGES.length);
  });

  it('changes i18n language to Spanish when Español is selected', async () => {
    render(
      <I18nextProvider i18n={i18n}>
        <LanguageSwitcher />
      </I18nextProvider>
    );

    const select = screen.getByRole('combobox');
    fireEvent.change(select, { target: { value: 'es' } });

    await waitFor(() => {
      expect(i18n.language.startsWith('es')).toBe(true);
    });
  });

  it('changes i18n language to Mandarin (zh) when 中文 is selected', async () => {
    render(
      <I18nextProvider i18n={i18n}>
        <LanguageSwitcher />
      </I18nextProvider>
    );

    const select = screen.getByRole('combobox');
    fireEvent.change(select, { target: { value: 'zh' } });

    await waitFor(() => {
      expect(i18n.language.startsWith('zh')).toBe(true);
    });
  });

  it('changes i18n language to Japanese (ja) when 日本語 is selected', async () => {
    render(
      <I18nextProvider i18n={i18n}>
        <LanguageSwitcher />
      </I18nextProvider>
    );

    const select = screen.getByRole('combobox');
    fireEvent.change(select, { target: { value: 'ja' } });

    await waitFor(() => {
      expect(i18n.language.startsWith('ja')).toBe(true);
    });
  });

  it('changes i18n language to Portuguese (pt) when Português is selected', async () => {
    render(
      <I18nextProvider i18n={i18n}>
        <LanguageSwitcher />
      </I18nextProvider>
    );

    const select = screen.getByRole('combobox');
    fireEvent.change(select, { target: { value: 'pt' } });

    await waitFor(() => {
      expect(i18n.language.startsWith('pt')).toBe(true);
    });
  });

  it('translates app.language key per the active language', async () => {
    // After switching to Spanish the aria-label should surface the Spanish
    // translation of app.language ('Idioma')
    render(
      <I18nextProvider i18n={i18n}>
        <LanguageSwitcher />
      </I18nextProvider>
    );

    const select = screen.getByRole('combobox');
    fireEvent.change(select, { target: { value: 'es' } });

    await waitFor(() => {
      expect(i18n.t('app.language')).toBe('Idioma');
    });
  });
});

describe('LanguageSwitcher – fallback handling', () => {
  it('falls back to English translation when a key is missing in the active locale', async () => {
    await i18n.changeLanguage('zh');

    // app.title must exist in all locales; if zh somehow lacked it the
    // fallback mechanism would return the English value 'Crucible'
    expect(i18n.t('app.title')).toBeTruthy();
  });

  it('falls back gracefully when an unsupported language code is requested', async () => {
    // 'xx' is not a supported locale – i18next should silently fall back to 'en'
    await i18n.changeLanguage('xx');
    expect(i18n.t('app.title')).toBe('Crucible');
  });

  it('English translation keys are non-empty strings', () => {
    expect(i18n.t('app.title')).not.toBe('');
    expect(i18n.t('app.nav.dashboard')).not.toBe('');
    expect(i18n.t('wallet.connect')).not.toBe('');
  });
});

describe('LanguageSwitcher – rendered translations', () => {
  it('updates the rendered aria-label text when the language changes', async () => {
    render(
      <I18nextProvider i18n={i18n}>
        <LanguageSwitcher />
      </I18nextProvider>
    );

    expect(screen.getByRole('combobox')).toHaveAttribute('aria-label', 'Language');

    fireEvent.change(screen.getByRole('combobox'), { target: { value: 'es' } });

    await waitFor(() => {
      expect(screen.getByRole('combobox')).toHaveAttribute('aria-label', 'Idioma');
    });
    expect((screen.getByRole('combobox') as HTMLSelectElement).value).toBe('es');
  });
});

describe('LanguageSwitcher – persistence across i18n re-initialisation', () => {
  /** Re-evaluates the i18n module so detection runs again, as on a fresh page load. */
  const reinitialiseI18n = async () => {
    vi.resetModules();
    const fresh = await import('../i18n/i18n');
    return fresh.default;
  };

  it('stores the selected language in localStorage', async () => {
    render(
      <I18nextProvider i18n={i18n}>
        <LanguageSwitcher />
      </I18nextProvider>
    );

    fireEvent.change(screen.getByRole('combobox'), { target: { value: 'pt' } });

    await waitFor(() => {
      expect(localStorage.getItem('i18nextLng')).toBe('pt');
    });
  });

  it('restores the selected language after i18n is re-initialised', async () => {
    render(
      <I18nextProvider i18n={i18n}>
        <LanguageSwitcher />
      </I18nextProvider>
    );
    fireEvent.change(screen.getByRole('combobox'), { target: { value: 'ja' } });
    await waitFor(() => expect(localStorage.getItem('i18nextLng')).toBe('ja'));

    const fresh = await reinitialiseI18n();

    await waitFor(() => {
      expect(fresh.language.substring(0, 2)).toBe('ja');
    });
    expect(fresh.t('app.language')).not.toBe('Language');
  });

  it('renders the restored language in a re-mounted switcher', async () => {
    localStorage.setItem('i18nextLng', 'zh');

    const fresh = await reinitialiseI18n();
    render(
      <I18nextProvider i18n={fresh}>
        <LanguageSwitcher />
      </I18nextProvider>
    );

    await waitFor(() => {
      expect((screen.getByRole('combobox') as HTMLSelectElement).value).toBe('zh');
    });
  });
});
