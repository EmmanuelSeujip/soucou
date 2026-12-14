import { useLayoutEffect, useMemo, useRef, type ChangeEvent, type SyntheticEvent } from "react";
import FullButton from "../share/ui/button/full-button.tsx";
import WriteButton from "../share/ui/button/WriteButton.tsx";
import Text from "../share/ui/basic/Text.tsx";
import expressionStore from "../../store/expression-store.tsx";
import renderMathToHtml from "../../utils/render-math-to-html.ts";

type ExpressionViewProps = {
  indication: string;
};

type KeypadKey = {
  label: string;
  insertion: string;
  display?: string;
  cursorOffset?: number;
};

const keypadRows: KeypadKey[][] = [
  [
    { label: "7", insertion: "7" },
    { label: "8", insertion: "8" },
    { label: "9", insertion: "9" },
    { label: "sin", display: "sin(x)", insertion: "sin()", cursorOffset: 4 },
    { label: "cos", display: "cos(x)", insertion: "cos()", cursorOffset: 4 },
    { label: "tan", display: "tan(x)", insertion: "tan()", cursorOffset: 4 },
  ],
  [
    { label: "4", insertion: "4" },
    { label: "5", insertion: "5" },
    { label: "6", insertion: "6" },
    { label: "exp", display: "exp(x)", insertion: "exp()", cursorOffset: 4 },
    { label: "ln", display: "ln(x)", insertion: "ln()", cursorOffset: 3 },
    { label: "x²", display: "x^2", insertion: "^()", cursorOffset: 2 },
  ],
  [
    { label: "1", insertion: "1" },
    { label: "2", insertion: "2" },
    { label: "3", insertion: "3" },
    { label: "+", insertion: "+" },
    { label: "−", insertion: "-" },
    { label: "×", display: "1*2", insertion: "*" },
  ],
  [
    { label: "0", insertion: "0" },
    { label: ".", insertion: "." },
    { label: "x", insertion: "x" },
    { label: "÷", display: "1/2", insertion: "/" },
    { label: "(", insertion: "(" },
    { label: ")", insertion: ")" },
  ],
  [
    { label: "Fraction", display: "1/2", insertion: "()/()", cursorOffset: 1 },
  ],
];

const ExpressionView = ({ indication }: ExpressionViewProps) => {
  const expression = expressionStore((state) => state.expression);
  const setExpression = expressionStore((state) => state.setExpression);
  const textareaRef = useRef<HTMLTextAreaElement>(null);
  const selectionRef = useRef({ start: expression.length, end: expression.length });
  const pendingCaretRef = useRef<number | null>(null);
  const html = useMemo(() => renderMathToHtml(expression), [expression]);

  useLayoutEffect(() => {
    const caret = pendingCaretRef.current;
    const textarea = textareaRef.current;
    if (caret === null || !textarea) return;

    textarea.focus();
    textarea.setSelectionRange(caret, caret);
    selectionRef.current = { start: caret, end: caret };
    pendingCaretRef.current = null;
  }, [expression]);

  const insertText = (text: string, cursorOffset = text.length) => {
    const { start, end } = selectionRef.current;
    const nextExpression = `${expression.slice(0, start)}${text}${expression.slice(end)}`;
    const caret = start + cursorOffset;

    selectionRef.current = { start: caret, end: caret };
    pendingCaretRef.current = caret;
    setExpression(nextExpression);
  };

  const handleChange = (event: ChangeEvent<HTMLTextAreaElement>) => {
    const { value, selectionStart, selectionEnd } = event.currentTarget;
    selectionRef.current = { start: selectionStart, end: selectionEnd };
    setExpression(value);
  };

  const handleSelectionChange = (event: SyntheticEvent<HTMLTextAreaElement>) => {
    const { selectionStart, selectionEnd } = event.currentTarget;
    selectionRef.current = { start: selectionStart, end: selectionEnd };
  };

  const handleBackspace = () => {
    const { start, end } = selectionRef.current;
    if (start === end && start === 0) return;

    const deletionStart = start === end ? start - 1 : start;
    const nextExpression = `${expression.slice(0, deletionStart)}${expression.slice(end)}`;
    selectionRef.current = { start: deletionStart, end: deletionStart };
    pendingCaretRef.current = deletionStart;
    setExpression(nextExpression);
  };

  return (
    <section className="flex flex-col gap-3 rounded border border-violet-400 p-3 shadow shadow-violet-200">
      <div className="flex items-center justify-between">
        <Text>Expression</Text>
        <div className="rounded-full bg-violet-200 px-2 py-1 text-xs font-semibold text-violet-700">
          {indication}
        </div>
      </div>

      <label className="sr-only" htmlFor="expression-input">Saisir une expression</label>
      <textarea
        ref={textareaRef}
        id="expression-input"
        aria-label="Saisir une expression"
        className="min-h-20 w-full resize-y rounded border border-violet-200 bg-white p-3 font-mono text-base outline-violet-600"
        value={expression}
        onChange={handleChange}
        onSelect={handleSelectionChange}
        onKeyUp={handleSelectionChange}
        placeholder="Exemple : x^2 + 2x + 1"
      />

      <div className="min-h-12 overflow-x-auto py-2 text-3xl" aria-live="polite">
        {html
          ? <span dangerouslySetInnerHTML={{ __html: html }} />
          : expression || <span className="text-base text-gray-400">L’expression s’affichera ici.</span>}
      </div>

      <div className="flex flex-col gap-2" role="group" aria-label="Clavier mathématique">
        {keypadRows.map((row, rowIndex) => (
          <div key={rowIndex} className="flex flex-wrap gap-2">
            {row.map((key) => (
              <WriteButton
                key={key.label}
                expression={key.display ?? key.label}
                aria-label={key.label === "Fraction" ? "Insérer une fraction" : `Insérer ${key.label}`}
                className="min-w-11 justify-center !rounded-lg !px-3 !py-2"
                onClick={() => insertText(key.insertion, key.cursorOffset)}
              >
                {key.label}
              </WriteButton>
            ))}
            {rowIndex === keypadRows.length - 1 && (
              <>
                <FullButton
                  type="button"
                  aria-label="Effacer le caractère précédent"
                  className="!rounded-lg"
                  onClick={handleBackspace}
                >
                  ⌫
                </FullButton>
                <FullButton
                  type="button"
                  className="!rounded-lg"
                  onClick={() => {
                    selectionRef.current = { start: 0, end: 0 };
                    pendingCaretRef.current = expression ? 0 : null;
                    setExpression("");
                    if (!expression) {
                      textareaRef.current?.focus();
                      textareaRef.current?.setSelectionRange(0, 0);
                    }
                  }}
                >
                  Effacer tout
                </FullButton>
              </>
            )}
          </div>
        ))}
      </div>

      <div className="flex justify-end">
        <FullButton type="button">Résoudre</FullButton>
      </div>
    </section>
  );
};

export default ExpressionView;
