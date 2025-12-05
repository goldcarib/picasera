import { useAppStore } from '../stores/appStore';
import { applyTheme as applyThemeCore, themes, Theme, ThemeName } from '../themes';

export interface UseThemeReturn {
  currentTheme: ThemeName;
  applyTheme: (themeName: ThemeName) => void;
  themes: Theme[];
}

/**
 * Hook for managing theme state and application
 * @returns Current theme, applyTheme function, and available themes
 */
export function useTheme(): UseThemeReturn {
  const { settings } = useAppStore();
  const currentTheme = settings.theme;

  const applyTheme = (themeName: ThemeName) => {
    applyThemeCore(themeName);
  };

  const themeList = Object.values(themes);

  return {
    currentTheme,
    applyTheme,
    themes: themeList,
  };
}
