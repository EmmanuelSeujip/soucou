import FullButton from "./full-button.tsx";
import * as React from "react";
import {useMemo} from "react";
import { parse } from "mathjs";
import katex from "katex";

type Props = {
  expression?: string;
  className?: string;
} & React.ButtonHTMLAttributes<HTMLButtonElement>;
const WriteButton = ({expression="", className = "", ...props }: Props) => {
  const html = useMemo(() => {
    try {
      const latex = parse(expression).toTex();

      return katex.renderToString(latex, {
        throwOnError: false,
        displayMode: false,
      });
    } catch {
      return null;
    }
  }, [expression]);

  if (!html) {
    return <FullButton className={className} {...props}>
      {expression}
    </FullButton>;
  }

  return <span dangerouslySetInnerHTML={{ __html: html }} />;
}
export default WriteButton;