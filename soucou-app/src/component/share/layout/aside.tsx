import { NavLink } from "react-router";
import "@fontsource/kalam/400.css";
import "@fontsource/kalam/700.css";
import logo from "../../../assets/icone.webp";

interface AsideRoute {
  name: string;
  description: string;
  link: string;
  /** Couleur de l'intercalaire */
  color: string;
}

const routes: AsideRoute[] = [
  { name: "Solve", description: "Résous tes exercices", link: "", color: "#ffd84d" },
  { name: "Tutor", description: "Apprends pas à pas", link: "tutor", color: "#9fe0a8" },
  { name: "Progress", description: "Suis tes progrès", link: "progress", color: "#ffb3b3" },
];

// Réglure Seyès des cahiers : interlignes fins, ligne forte tous les 32px
const seyes = {
  backgroundColor: "#fdfdfb",
  backgroundImage: [
    "repeating-linear-gradient(to bottom, transparent 0 31px, #b9c4ee 31px 32px)",
    "repeating-linear-gradient(to bottom, transparent 0 7px, #e6eaf8 7px 8px)",
    "repeating-linear-gradient(to right, transparent 0 31px, #e0e5f7 31px 32px)",
  ].join(","),
};

const Aside = () => (
  <aside
    style={seyes}
    className="relative hidden w-72 shrink-0 flex-col border-r-2 border-[#1f2a6b] py-8 text-[#1f2a6b] lg:flex"
  >
    {/* Marge rouge */}
    <div aria-hidden="true" className="absolute inset-y-0 left-8 w-0.5 bg-[#e4575b]" />

    {/* Étiquette de cahier */}
    <div className="relative ml-12 mr-5 -rotate-2 border-2 border-[#1f2a6b] bg-white p-1 shadow-[4px_4px_0_#1f2a6b]">
      <div className="flex items-center gap-3 border border-[#1f2a6b] px-3 py-2">
        <img src={logo} alt="" className="size-11 rounded-full object-cover" />
        <div className="font-['Kalam',cursive]">
          <p className="text-2xl font-bold leading-7">Soucou</p>
          <p className="text-sm leading-5">Cahier d’exercices</p>
        </div>
      </div>
    </div>

    {/* Intercalaires */}
    <nav aria-label="Navigation principale" className="relative mt-12 flex flex-col gap-3">
      {routes.map((route) => (
        <NavLink
          key={route.link}
          to={`/${route.link}`}
          end={route.link === ""}
          className={({ isActive }) =>
            `relative block rounded-l-lg border-2 border-r-0 py-3 pl-5 pr-4 transition-[margin,background-color] duration-200 motion-reduce:transition-none focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#1f2a6b] ${
              isActive
                ? "ml-4 border-[#1f2a6b]"
                : "ml-12 border-transparent hover:ml-9 hover:bg-white"
            }`
          }
          style={({ isActive }) => ({
            backgroundColor: isActive ? route.color : undefined,
          })}
        >
          {({ isActive }) => (
            <>
              {!isActive && (
                <span
                  aria-hidden="true"
                  className="absolute inset-y-1 right-0 w-3 rounded-l"
                  style={{ backgroundColor: route.color }}
                />
              )}
              <span className="block font-['Kalam',cursive] text-xl font-bold leading-7">
                {route.name}
              </span>
              <span className="block text-xs">{route.description}</span>
            </>
          )}
        </NavLink>
      ))}
    </nav>

    <p className="relative mt-auto ml-12 mr-5 -rotate-1 font-['Kalam',cursive] text-base leading-8 text-[#c8353a]">
      Montre toutes les étapes de ton calcul.
    </p>
  </aside>
);

export default Aside;