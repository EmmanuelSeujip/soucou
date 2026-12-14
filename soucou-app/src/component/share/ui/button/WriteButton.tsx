import FullButton from "./full-button.tsx";
import * as React from "react";
import {useMemo} from "react";
import renderMathToHtml from "../../../../utils/render-math-to-html.ts";

type Props = {
  expression?: string;
  className?: string;
} & React.ButtonHTMLAttributes<HTMLButtonElement>;
const WriteButton = ({expression="", className = "", ...props }: Props) => {
  const html = useMemo(() => renderMathToHtml(expression), [expression]);

  if (!html) {
    return <FullButton className={className} {...props}>
      {expression}
    </FullButton>;
  }

  return <span dangerouslySetInnerHTML={{ __html: html }} />;
}
export default WriteButton;