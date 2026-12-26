import 'vuetify/styles'
import { type ThemeDefinition } from 'vuetify'

export const rosePineMain: ThemeDefinition = {
  dark: true,
  colors: {
    // Surfaces & Neutrals
    background: '#191724',       // Base
    surface: '#1f1d2e',          // Surface
    'surface-bright': '#26233a', // Overlay
    'surface-light': '#26233a',  // Overlay
    'surface-variant': '#403d52',// Highlight Med
    'on-background': '#e0def4',  // Text
    'on-surface': '#e0def4',     // Text
    'on-surface-variant': '#908caa', // Subtle

    // Accents
    primary: '#ebbcba',          // Rose
    'on-primary': '#191724',     // Base (high contrast on pastel Rose)
    secondary: '#c4a7e7',        // Iris
    'on-secondary': '#191724',   // Base
    error: '#eb6f92',            // Love
    'on-error': '#191724',       // Base
    warning: '#f6c177',          // Gold
    'on-warning': '#191724',     // Base
    info: '#9ccfd8',             // Foam
    'on-info': '#191724',        // Base
    success: '#31748f',          // Pine
    'on-success': '#e0def4',     // Text (Pine is dark enough for light text)

    // Raw Rosé Pine utility tokens (enables text-iris, bg-love, etc.)
    base: '#191724',
    overlay: '#26233a',
    muted: '#6e6a86',
    subtle: '#908caa',
    text: '#e0def4',
    love: '#eb6f92',
    gold: '#f6c177',
    rose: '#ebbcba',
    pine: '#31748f',
    foam: '#9ccfd8',
    iris: '#c4a7e7',
  },
  variables: {
    'border-color': '#908caa',   // Subtle
    'border-opacity': 0.2,
    'high-emphasis-opacity': 0.95,
    'medium-emphasis-opacity': 0.72,
    'disabled-opacity': 0.42,
    'hover-opacity': 0.08,
    'focus-opacity': 0.14,
    'selected-opacity': 0.12,
    'activated-opacity': 0.14,
  },
}

export const rosePineMoon: ThemeDefinition = {
  dark: true,
  colors: {
    background: '#232136',       // Base
    surface: '#2a273f',          // Surface
    'surface-bright': '#393552', // Overlay
    'surface-light': '#393552',  // Overlay
    'surface-variant': '#44415a',// Highlight Med
    'on-background': '#e0def4',  // Text
    'on-surface': '#e0def4',     // Text
    'on-surface-variant': '#908caa',

    primary: '#ea9a97',          // Rose
    'on-primary': '#232136',
    secondary: '#c4a7e7',        // Iris
    'on-secondary': '#232136',
    error: '#eb6f92',            // Love
    'on-error': '#232136',
    warning: '#f6c177',          // Gold
    'on-warning': '#232136',
    info: '#9ccfd8',             // Foam
    'on-info': '#232136',
    success: '#3e8fb0',          // Pine
    'on-success': '#e0def4',

    base: '#232136',
    overlay: '#393552',
    muted: '#6e6a86',
    subtle: '#908caa',
    text: '#e0def4',
    love: '#eb6f92',
    gold: '#f6c177',
    rose: '#ea9a97',
    pine: '#3e8fb0',
    foam: '#9ccfd8',
    iris: '#c4a7e7',
  },
  variables: {
    'border-color': '#908caa',
    'border-opacity': 0.2,
    'high-emphasis-opacity': 0.95,
    'medium-emphasis-opacity': 0.72,
    'disabled-opacity': 0.42,
    'hover-opacity': 0.08,
    'focus-opacity': 0.14,
    'selected-opacity': 0.12,
    'activated-opacity': 0.14,
  },
}

export const rosePineDawn: ThemeDefinition = {
  dark: false,
  colors: {
    background: '#faf4ed',       // Base
    surface: '#fffaf3',          // Surface
    'surface-bright': '#fffaf3', // Surface
    'surface-light': '#f2e9e1',  // Overlay
    'surface-variant': '#dfdad9',// Highlight Med
    'on-background': '#464261',  // Text
    'on-surface': '#464261',     // Text
    'on-surface-variant': '#797593', // Subtle

    primary: '#d7827e',          // Rose
    'on-primary': '#faf4ed',     // Base (light text on deeper Dawn Rose)
    secondary: '#907aa9',        // Iris
    'on-secondary': '#faf4ed',
    error: '#b4637a',            // Love
    'on-error': '#faf4ed',
    warning: '#ea9d34',          // Gold
    'on-warning': '#464261',     // Text (Gold is bright, dark text reads better)
    info: '#56949f',             // Foam
    'on-info': '#faf4ed',
    success: '#286983',          // Pine
    'on-success': '#faf4ed',

    base: '#faf4ed',
    overlay: '#f2e9e1',
    muted: '#9893a5',
    subtle: '#797593',
    text: '#464261',
    love: '#b4637a',
    gold: '#ea9d34',
    rose: '#d7827e',
    pine: '#286983',
    foam: '#56949f',
    iris: '#907aa9',
  },
  variables: {
    'border-color': '#797593',   // Subtle
    'border-opacity': 0.22,
    'high-emphasis-opacity': 0.92,
    'medium-emphasis-opacity': 0.72,
    'disabled-opacity': 0.42,
    'hover-opacity': 0.06,
    'focus-opacity': 0.12,
    'selected-opacity': 0.1,
    'activated-opacity': 0.12,
  },
}

/*
export default createVuetify({
  theme: {
    defaultTheme: 'rosePineMain',
    themes: {
      rosePineMain,
      rosePineMoon,
      rosePineDawn,
    },
  },
})
*/
