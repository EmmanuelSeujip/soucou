import { create } from "zustand";


interface State {
  expression: string;
  setExpression: (expression: string) => void;
}
const expressionStore = create<State>((set) => ({
  expression: "x^2 + sin(x)",
  setExpression: (expression) => set({ expression })
}));

export  default expressionStore;