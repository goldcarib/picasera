/**
 * HSL adjustments for a single color channel
 */
export interface HSLChannelAdjustment {
  hue: number;        // -180 to +180 degrees
  saturation: number; // -100 to +100
  luminance: number;  // -100 to +100
}

/**
 * HSL adjustments for all color channels
 */
export interface HSLAdjustments {
  red: HSLChannelAdjustment;
  orange: HSLChannelAdjustment;
  yellow: HSLChannelAdjustment;
  green: HSLChannelAdjustment;
  cyan: HSLChannelAdjustment;
  blue: HSLChannelAdjustment;
  purple: HSLChannelAdjustment;
  magenta: HSLChannelAdjustment;
}

/**
 * A point on a curve (x, y coordinates)
 */
export interface CurvePoint {
  x: number; // 0.0 to 1.0
  y: number; // 0.0 to 1.0
}

/**
 * Curve adjustments for RGB and individual channels
 */
export interface CurveAdjustments {
  rgb: CurvePoint[];
  red: CurvePoint[];
  green: CurvePoint[];
  blue: CurvePoint[];
}

/**
 * Split toning parameters
 */
export interface SplitToningParams {
  highlights_hue: number;        // 0 to 360 degrees
  highlights_saturation: number; // 0 to 100
  shadows_hue: number;           // 0 to 360 degrees
  shadows_saturation: number;    // 0 to 100
  balance: number;               // -100 to +100
}

/**
 * Color wheel adjustment (2D vector in color space)
 */
export interface ColorWheelAdjustment {
  x: number; // -1.0 to +1.0
  y: number; // -1.0 to +1.0
}

/**
 * Color wheel parameters for shadows, midtones, and highlights
 */
export interface ColorWheelParams {
  shadows: ColorWheelAdjustment;
  midtones: ColorWheelAdjustment;
  highlights: ColorWheelAdjustment;
}

/**
 * Complete color grading parameters
 */
export interface ColorGradingParams {
  hsl: HSLAdjustments;
  curves: CurveAdjustments;
  split_toning: SplitToningParams;
  color_wheels: ColorWheelParams;
  lut_path: string | null;
  lut_intensity: number; // 0.0 to 1.0
}

/**
 * Color grading preset
 */
export interface ColorGradingPreset {
  name: string;
  params: ColorGradingParams;
  created_at: number;
}

/**
 * Creates default HSL channel adjustment
 */
export const createDefaultHSLChannel = (): HSLChannelAdjustment => ({
  hue: 0,
  saturation: 0,
  luminance: 0,
});

/**
 * Creates default HSL adjustments
 */
export const createDefaultHSL = (): HSLAdjustments => ({
  red: createDefaultHSLChannel(),
  orange: createDefaultHSLChannel(),
  yellow: createDefaultHSLChannel(),
  green: createDefaultHSLChannel(),
  cyan: createDefaultHSLChannel(),
  blue: createDefaultHSLChannel(),
  purple: createDefaultHSLChannel(),
  magenta: createDefaultHSLChannel(),
});

/**
 * Creates default curve adjustments (linear)
 */
export const createDefaultCurves = (): CurveAdjustments => {
  const linear: CurvePoint[] = [
    { x: 0, y: 0 },
    { x: 1, y: 1 },
  ];
  
  return {
    rgb: [...linear],
    red: [...linear],
    green: [...linear],
    blue: [...linear],
  };
};

/**
 * Creates default split toning parameters
 */
export const createDefaultSplitToning = (): SplitToningParams => ({
  highlights_hue: 0,
  highlights_saturation: 0,
  shadows_hue: 0,
  shadows_saturation: 0,
  balance: 0,
});

/**
 * Creates default color wheel adjustment
 */
export const createDefaultColorWheel = (): ColorWheelAdjustment => ({
  x: 0,
  y: 0,
});

/**
 * Creates default color wheel parameters
 */
export const createDefaultColorWheels = (): ColorWheelParams => ({
  shadows: createDefaultColorWheel(),
  midtones: createDefaultColorWheel(),
  highlights: createDefaultColorWheel(),
});

/**
 * Creates default color grading parameters
 */
export const createDefaultColorGrading = (): ColorGradingParams => ({
  hsl: createDefaultHSL(),
  curves: createDefaultCurves(),
  split_toning: createDefaultSplitToning(),
  color_wheels: createDefaultColorWheels(),
  lut_path: null,
  lut_intensity: 1.0,
});
