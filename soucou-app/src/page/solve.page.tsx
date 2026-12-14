import MultipleMenu from "../component/share/ui/menu/multiple-menu.tsx";
import routerStore from "../store/router-store.ts";
import TutorChat from "../component/solve/tutor-chat.tsx";
import ExpressionView from "../component/solve/expression-view.tsx";

const SolvePage = () => {
  return (<section className="flex flex-col lg:flex-row gap-4 w-full px-4 md:px-8 ">
      <div className="w-full md:w-[65%] lg:w-[65%]">
        <MultipleMenu index={routerStore.getState().actualRouteIndex} listOption={routerStore.getState().getListRoutes()} click={routerStore.getState().setActualRouteIndex}
                      className="w-full justify-around"/>
        <ExpressionView indication="Derivative with respect to x" />
      </div>
      <div className="w-full md:w-[65%]  lg:w-[35%]">
        <TutorChat/>
      </div>
  </section>)
}

export default SolvePage;