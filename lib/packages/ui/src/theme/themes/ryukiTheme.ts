import { createTheme } from '@mui/material/styles';

export const ryukiTheme = createTheme({
  palette: {
    mode: 'dark',
    primary: {
      main: '#D91E36', // Metallic Crimson Chest & Shoulder Armor
      light: '#FF4D64',
      dark: '#961123',
      contrastText: '#FFF8F9',
    },
    secondary: {
      main: '#E6B838', // Gold Crest, Horns & Armor Trim
      contrastText: '#141112',
    },
    info: {
      main: '#ff6200', // Brushed Silver Dragvisor / Vent Slats
    },
    error: {
      main: '#FF2A3C', // Final Vent / Advent Card Alert Red
    },
    background: {
      default: '#100E10', // Matte Carbon-Black Undersuit
      paper: '#1B1619', // Dark Gunmetal Armor Panel
    },
    text: {
      primary: '#F3ECEE', // Crisp Silver-White Readouts
      secondary: '#D6B97A', // Muted Gold Labels
    },
    divider: 'rgba(230, 184, 56, 0.32)',
  },
  shape: {
    borderRadius: 0, // Sharp, bladed angles instead of rounded corners
  },
  typography: {
    fontFamily: '"Rajdhani", "Orbitron", sans-serif',
    h1: {
      fontFamily: '"Orbitron", sans-serif',
      fontWeight: 800,
      letterSpacing: '0.18em',
      textTransform: 'uppercase',
      color: '#F3ECEE',
      textShadow: '0 0 14px rgba(217, 30, 54, 0.55)',
    },
    h2: {
      fontFamily: '"Orbitron", sans-serif',
      fontWeight: 700,
      letterSpacing: '0.12em',
      textTransform: 'uppercase',
      color: '#E6B838',
    },
    subtitle1: {
      fontFamily: '"JetBrains Mono", monospace',
      letterSpacing: '0.08em',
      fontSize: '0.85rem',
    },
    button: {
      fontFamily: '"Orbitron", sans-serif',
      fontWeight: 700,
      letterSpacing: '0.12em',
      textTransform: 'uppercase',
    },
  },
  components: {
    MuiCssBaseline: {
      styleOverrides: {
        body: {
          backgroundColor: '#100E10',
          // Metallic crimson top-lighting over dark mirror-world slate
          backgroundImage: `
            radial-gradient(circle at 50% 0%, rgba(217, 30, 54, 0.22) 0%, rgba(16, 14, 16, 0.96) 62%),
            repeating-linear-gradient(
              -45deg,
              rgba(200, 208, 216, 0.025) 0px,
              rgba(200, 208, 216, 0.025) 2px,
              transparent 2px,
              transparent 10px
            )
          `,
          backgroundAttachment: 'fixed',
        },
      },
    },
    MuiPaper: {
      styleOverrides: {
        root: {
          backgroundImage:
            'linear-gradient(160deg, rgba(217, 30, 54, 0.14) 0%, rgba(27, 22, 25, 0.95) 45%, rgba(16, 14, 16, 0.98) 100%)',
          border: '1px solid rgba(230, 184, 56, 0.55)',
          boxShadow:
            'inset 0 1px 0 rgba(200, 208, 216, 0.25), 0 10px 28px rgba(0, 0, 0, 0.65)',
          // Swept blade/visor chamfered silhouette
          clipPath:
            'polygon(18px 0, calc(100% - 18px) 0, 100% 18px, 100% calc(100% - 12px), calc(100% - 12px) 100%, 12px 100%, 0 calc(100% - 12px), 0 18px)',
        },
      },
    },
    MuiButton: {
      styleOverrides: {
        root: {
          padding: '9px 24px',
          borderRadius: 0,
          clipPath:
            'polygon(10px 0, 100% 0, 100% calc(100% - 10px), calc(100% - 10px) 100%, 0 100%, 0 10px)',
          transition: 'all 0.2s ease',
        },
      },
      variants: [
        {
          props: { variant: 'contained', color: 'primary' },
          style: {
            background: 'linear-gradient(180deg, #E32B44 0%, #9E1225 100%)',
            color: '#FFF8F9',
            border: '1px solid #E6B838',
            boxShadow: '0 0 14px rgba(217, 30, 54, 0.45)',
            '&:hover': {
              background: 'linear-gradient(180deg, #FF425B 0%, #B8172D 100%)',
              boxShadow: '0 0 22px rgba(230, 184, 56, 0.5)',
            },
          },
        },
        {
          props: { variant: 'contained', color: 'secondary' },
          style: {
            background: 'linear-gradient(180deg, #F2C94C 0%, #B8861B 100%)',
            color: '#141112',
            border: '1px solid #FFF2C6',
            '&:hover': {
              background: 'linear-gradient(180deg, #FFE07D 0%, #CF9B24 100%)',
            },
          },
        },
        {
          props: { variant: 'outlined', color: 'primary' },
          style: {
            borderColor: 'rgba(200, 208, 216, 0.55)',
            color: '#F3ECEE',
            '&:hover': {
              borderColor: '#E6B838',
              backgroundColor: 'rgba(217, 30, 54, 0.16)',
            },
          },
        },
      ],
    },
    MuiTableCell: {
      styleOverrides: {
        root: {
          borderBottom: '1px solid rgba(230, 184, 56, 0.22)',
          fontSize: '0.78rem',
          letterSpacing: '0.04em',
        },
        head: {
          fontWeight: 700,
          fontSize: '0.7rem',
          letterSpacing: '0.16em',
          textTransform: 'uppercase',
          color: '#E6B838',
          backgroundColor: 'rgba(217, 30, 54, 0.08)',
          textShadow: '0 0 8px rgba(217, 30, 54, 0.6)',
        },
      },
    },
    MuiLinearProgress: {
      styleOverrides: {
        root: {
          height: 8,
          backgroundColor: 'rgba(200, 208, 216, 0.12)',
          border: '1px solid rgba(230, 184, 56, 0.35)',
        },
        bar: {
          background: 'linear-gradient(90deg, #D91E36 0%, #E6B838 100%)',
        },
      },
    },
  },
});
