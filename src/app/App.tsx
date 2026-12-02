import { Splash } from '@/app/App.styles';
import { AppShell } from '@/app/AppShell';
import { ImportsProvider } from '@/app/state/Imports';
import { NavigationProvider } from '@/app/state/Navigation';
import { SyncProvider } from '@/app/state/Sync';
import { DEFAULT_FONT, findFont } from '@/app/theme/fonts';
import { GlobalStyles } from '@/app/theme/GlobalStyles';
import { DEFAULT_PALETTE, findPalette } from '@/app/theme/palettes';
import { Text } from '@/components/ui-kit/Text.styles';
import { useSettings } from '@/hooks/UseSettings';
import { useTheme } from '@/hooks/UseTheme';
import { I18nProvider } from '@/i18n/I18n';
import logo from '@/resources/icon.svg';
import { SetupScreen } from '@/screens/setup/SetupScreen';

/**
 * Root component: loads the settings, applies the appearance and shows the
 * first-run setup until a bank is chosen.
 */
const App = () => {
  const { settings, error, save } = useSettings();
  useTheme(settings?.theme ?? 'system', settings?.density ?? 'comfortable');

  const content = (() => {
    if (error) {
      return (
        <Splash>
          <img src={logo} alt="" />
          <Text $tone="danger">{error}</Text>
        </Splash>
      );
    }

    if (!settings) {
      return (
        <Splash data-tauri-drag-region>
          <img src={logo} alt="" />
        </Splash>
      );
    }

    if (settings.bank === '') {
      return <SetupScreen settings={settings} onSettings={save} />;
    }

    return (
      <NavigationProvider>
        <ImportsProvider>
          <SyncProvider settings={settings}>
            <AppShell settings={settings} onSettings={save} />
          </SyncProvider>
        </ImportsProvider>
      </NavigationProvider>
    );
  })();

  return (
    <I18nProvider preference={settings?.language ?? 'system'}>
      <GlobalStyles
        $palette={findPalette(settings?.palette ?? DEFAULT_PALETTE)}
        $fontStack={findFont(settings?.font ?? DEFAULT_FONT).stack}
      />
      {content}
    </I18nProvider>
  );
};

export { App };
