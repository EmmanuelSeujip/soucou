import {create} from "zustand";
export  interface SimpleRoute{
  name: string;
  link: string;
  description: string;
  color: string;
}
interface State {
  routes: SimpleRoute[];
  actualRouteIndex:number;
  setActualRouteIndex: (index:number) => void;
  getListRoutes: () => string[];
}

const routerStore= create<State>((set,get) => ({
  routes: [
    { name: "Derivative", link: "", description: "Calculate the derivatives", color: "#ffd84d" },
    { name: "Limit", link: "tutor", description: "Calculate the limits", color: "#9fe0a8" },
    { name: "Integral", link: "progress", description: "Calculate the integrals", color: "#ffb3b3" },
  ],
  actualRouteIndex: 0,
  setActualRouteIndex: (index:number) => set({ actualRouteIndex: index }),
  getListRoutes: () => {
    return get().routes.map((route: SimpleRoute) => route.name);
  }
}));

export default routerStore;