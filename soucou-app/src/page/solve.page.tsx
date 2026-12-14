import MultipleMenu from "../component/share/ui/menu/multiple-menu.tsx";
import {OPERATION_CONST} from "../constant/operation.constant.ts";
import renderMathToHtml from "../utils/render-math-to-html.ts";
import {useMemo} from "react";

const SolvePage = () => {
  let resolution = "x^2 + 2x + 1 = 0";
  const html = useMemo(() => renderMathToHtml(resolution), [resolution]);
  return (<section>
    <MultipleMenu index={0} listOption={OPERATION_CONST}/>
    <div>
      {html ? <span dangerouslySetInnerHTML={{ __html: html }} /> : resolution}
    </div>
  </section>)
}

export default SolvePage;