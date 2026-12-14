import { Routes, Route } from "react-router";
import Layout from "./component/share/layout/layout.tsx";
import SolvePage from "./page/solve.page.tsx";


export default function App() {
  return (
    <Routes>
      <Route element={<Layout />}>
        <Route path="/" element={<SolvePage />} />
      </Route>
    </Routes>
  );
}