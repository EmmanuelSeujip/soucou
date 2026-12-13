import {useState} from "react";
import Header from "./header.tsx";
import Aside from "./aside.tsx";
import {Outlet} from "react-router";

//Seyès ruling for notebooks: narrow line spacing, thick line every 32px
const seyes = {
  backgroundColor: "#fdfdfb",
  backgroundImage: [
    "repeating-linear-gradient(to bottom, transparent 0 31px, #b9c4ee 31px 32px)",
    "repeating-linear-gradient(to bottom, transparent 0 7px, #e6eaf8 7px 8px)",
    "repeating-linear-gradient(to right, transparent 0 31px, #e0e5f7 31px 32px)",
  ].join(","),
};

const Layout = () => {
  const [title, setTitle] = useState("What do you want to solve?");
  const [secondTitle, setSecondTitle] = useState("Saisis une expression ou importe une photo");

  return (

    <section className="flex h-screen w-screen flex-nowrap" style={seyes}>
      <Aside/>
      <main className="flex-1">
        <Header title={title} secondTitle={secondTitle}/>
        <div>
          <Outlet/>
        </div>
      </main>
    </section>
  );
}

export default Layout;