import { parse } from "mathjs";
import katex from "katex";

/**
 * Converts a raw mathematical expression into an HTML KaTeX string.
 * @param {string} expression The mathematical formula (e.g., "sin(x) + x^2")
 * @param {boolean} displayMode true for block-centered display, false for inline text
 * @returns The HTML string representing the mathematical expression, or null if it cannot be rendered.
 */
export default function renderMathToHtml(
  expression: string,
  displayMode: boolean = false
): string | null {
  if (!expression.trim()) return null;

  try {
    const latex = parse(expression).toTex();
    return katex.renderToString(latex, {
      throwOnError: false,
      displayMode,
    });
  } catch {
    return null;
  }
}
