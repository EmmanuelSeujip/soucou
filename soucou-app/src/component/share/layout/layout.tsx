import {useState} from "react";
import Header from "./header.tsx";
import Aside from "./aside.tsx";
import {Outlet} from "react-router";

const Layout = () => {
  const [title, setTitle] = useState("What do you want to solve?");
  const [secondTitle, setSecondTitle] = useState("Saisis une expression ou importe une photo");

  return (

    <section>
      <Aside/>
      <main className="">
        <Header title={title} secondTitle={secondTitle}/>
        <div>
          <Outlet/>
        </div>
      </main>
    </section>
  );
}

export default Layout;