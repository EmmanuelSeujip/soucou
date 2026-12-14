import FullButton from "./full-button.tsx";
import * as React from "react";
import {useMemo} from "react";
import renderMathToHtml from "../../../../utils/render-math-to-html.ts";

type Props = {
  expression?: string;
} & React.ButtonHTMLAttributes<HTMLButtonElement>;
const WriteButton = ({expression = "", className = "", children, ...props }: Props) => {
  const html = useMemo(() => renderMathToHtml(expression), [expression]);

  return (
    <FullButton type="button" className={className} {...props}>
      {html
        ? <span dangerouslySetInnerHTML={{ __html: html }} />
        : children ?? expression}
    </FullButton>
  );
}
export default WriteButton;