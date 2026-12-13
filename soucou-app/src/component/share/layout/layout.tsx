import {useState} from "react";
import Header from "./header.tsx";
import Aside from "./aside.tsx";
import {Outlet} from "react-router";

const Layout = () => {
  const [title, setTitle] = useState("What do you want to solve?");
  const [secondTitle, setSecondTitle] = useState("Saisis une expression ou importe une photo");

  return (

    <section className="flex h-screen w-screen flex-nowrap">
      <Aside/>
      <main className="p-10">
        <Header title={title} secondTitle={secondTitle}/>
        <div>
          <Outlet/>
        </div>
      </main>
    </section>
  );
}

export default Layout;