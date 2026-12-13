import { Routes, Route } from "react-router";
import Layout from "./component/share/layout/layout.tsx";


export default function App() {
  return (
    <Routes>
      <Route element={<Layout />}>
        <Route path="/" element={<div>Home</div>} />
        <Route path="/tutor" element={<div>Tutor</div>} />
        <Route path="/progress" element={<div>Progress</div>} />
      </Route>
    </Routes>
  );
}