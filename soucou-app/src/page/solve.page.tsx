import MultipleMenu from "../component/share/ui/menu/multiple-menu.tsx";
import renderMathToHtml from "../utils/render-math-to-html.ts";
import {useMemo} from "react";
import routerStore from "../store/router-store.ts";
import TutorChat from "../component/solve/tutor-chat.tsx";
import ExpressionView from "../component/solve/expression-view.tsx";

const SolvePage = () => {
  let resolution = "x^2 + 2x + 1 = 0";
  const html = useMemo(() => renderMathToHtml(resolution), [resolution]);
  return (<section className="flex flex-col lg:flex-row gap-4 w-full px-4 md:px-8 ">
      <div className="w-full md:w-[65%] lg:w-[65%]">
        <MultipleMenu index={routerStore.getState().actualRouteIndex} listOption={routerStore.getState().getListRoutes()} click={routerStore.getState().setActualRouteIndex}
                      className="w-full justify-around"/>
        <ExpressionView indication="Derivative with respect to x">
          {html ? <span dangerouslySetInnerHTML={{ __html: html }} /> : resolution}
        </ExpressionView>
      </div>
      <div className="w-full md:w-[65%]  lg:w-[35%]">
        <TutorChat/>
      </div>
  </section>)
}

export default SolvePage;