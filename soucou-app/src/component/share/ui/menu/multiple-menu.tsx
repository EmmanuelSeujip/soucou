/** Properties used to render a menu of selectable options. */
type MenuProps = {
  /** Zero-based index of the option to display as active. Defaults to `0`. */
  index: number;
  /** Labels to display as menu buttons. */
  listOption?: string[];
};

/**
 * Renders a horizontal menu of options and highlights the active one.
 *
 * @param props - The active option index and the option labels.
 * @returns A navigation element containing the menu buttons.
 */
const MultipleMenu = ({index=0, listOption}:MenuProps) => {
  return (<nav className="p-8 flex items-center gap-4">
    {listOption?.map((operation, i) => (
      <button key={i} className={`text-2xs text-violet-950  hover:bg-violet-50 p-2 rounded-md cursor-pointer hover:-translate-y-0.75 
                  transition duration-300 ease-in-out
        ${i === index ? " border-violet-600 border-b-4" : ""}
      `}>{operation}</button>
    ))}
  </nav>)
}

export default MultipleMenu;