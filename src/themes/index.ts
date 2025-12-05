// Theme System - Central theme definitions and application logic

export type ThemeName = 
  | 'dark' 
  | 'light' 
  | 'cool-azure' 
  | 'festive-cheer' 
  | 'spooky-season' 
  | 'cherry-blossom';

export interface ThemeColors {
  bgPrimary: string;
  bgSecondary: string;
  bgTertiary: string;
  textPrimary: string;
  textSecondary: string;
  accentPrimary: string;
  accentHover: string;
  borderColor: string;
}

export interface Theme {
  name: ThemeName;
  displayName: string;
  colors: ThemeColors;
}

export const themes: Record<ThemeName, Theme> = {
  'dark': {
    name: 'dark',
    displayName: 'Dark (Default)',
    colors: {
      bgPrimary: '#111827',      // gray-900
      bgSecondary: '#1F2937',    // gray-800
      bgTertiary: '#374151',     // gray-700
      textPrimary: '#F9FAFB',    // gray-50
      textSecondary: '#D1D5DB',  // gray-300
      accentPrimary: '#3B82F6',  // blue-500
      accentHover: '#2563EB',    // blue-600
      borderColor: '#4B5563',    // gray-600
    }
  },
  'light': {
    name: 'light',
    displayName: 'Light',
    colors: {
      bgPrimary: '#F0F0F0',
      bgSecondary: '#FFFFFF',
      bgTertiary: '#E5E5E5',
      textPrimary: '#1F2937',
      textSecondary: '#4B5563',
      accentPrimary: '#007AFF',
      accentHover: '#0051D5',
      borderColor: '#D1D5DB',
    }
  },
  'cool-azure': {
    name: 'cool-azure',
    displayName: 'Cool Azure',
    colors: {
      bgPrimary: '#1E3A5F',
      bgSecondary: '#2C5282',
      bgTertiary: '#3A6BA5',
      textPrimary: '#F0F9FF',
      textSecondary: '#BFDBFE',
      accentPrimary: '#007AFF',
      accentHover: '#0051D5',
      borderColor: '#4A7BA7',
    }
  },
  'festive-cheer': {
    name: 'festive-cheer',
    displayName: 'Festive Cheer',
    colors: {
      bgPrimary: '#0B4A2D',
      bgSecondary: '#0F5C38',
      bgTertiary: '#147A4A',
      textPrimary: '#F0FDF4',
      textSecondary: '#BBF7D0',
      accentPrimary: '#D22B2B',
      accentHover: '#B91C1C',
      borderColor: '#16A34A',
    }
  },
  'spooky-season': {
    name: 'spooky-season',
    displayName: 'Spooky Season',
    colors: {
      bgPrimary: '#421B4C',
      bgSecondary: '#5A2566',
      bgTertiary: '#7C3A8C',
      textPrimary: '#FAF5FF',
      textSecondary: '#E9D5FF',
      accentPrimary: '#FF7518',
      accentHover: '#EA580C',
      borderColor: '#A855F7',
    }
  },
  'cherry-blossom': {
    name: 'cherry-blossom',
    displayName: 'Cherry Blossom',
    colors: {
      bgPrimary: '#E0E0E0',
      bgSecondary: '#F5F5F5',
      bgTertiary: '#FAFAFA',
      textPrimary: '#2D2D2D',
      textSecondary: '#525252',
      accentPrimary: '#F7A8B8',
      accentHover: '#F472B6',
      borderColor: '#D4D4D4',
    }
  }
};

/**
 * Apply a theme by updating CSS custom properties on the document root
 * @param themeName - The name of the theme to apply
 */
export function applyTheme(themeName: ThemeName): void {
  const theme = getTheme(themeName);
  
  if (!theme) {
    console.warn(`Theme "${themeName}" not found, falling back to dark theme`);
    applyTheme('dark');
    return;
  }

  const root = document.documentElement;
  
  if (!root) {
    console.error('Document root element not found');
    return;
  }

  // Apply all theme colors as CSS variables
  root.style.setProperty('--bg-primary', theme.colors.bgPrimary);
  root.style.setProperty('--bg-secondary', theme.colors.bgSecondary);
  root.style.setProperty('--bg-tertiary', theme.colors.bgTertiary);
  root.style.setProperty('--text-primary', theme.colors.textPrimary);
  root.style.setProperty('--text-secondary', theme.colors.textSecondary);
  root.style.setProperty('--accent-primary', theme.colors.accentPrimary);
  root.style.setProperty('--accent-hover', theme.colors.accentHover);
  root.style.setProperty('--border-color', theme.colors.borderColor);
}

/**
 * Get a theme by name
 * @param themeName - The name of the theme to retrieve
 * @returns The theme object or undefined if not found
 */
export function getTheme(themeName: ThemeName): Theme | undefined {
  return themes[themeName];
}
