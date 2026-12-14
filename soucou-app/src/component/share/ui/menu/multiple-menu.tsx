import * as React from "react";

/** Properties used to render a menu of selectable options. */
type MenuProps = React.ComponentPropsWithoutRef<"nav"> & {
  index: number;
  listOption: string[];
  click?: (index: number) => void;

};

/**
 * Renders a horizontal menu of options and highlights the active one.
 *
 * @param index - The index of the currently active option.
 * @param listOption - An array of option labels to display in the menu.
 * @param click - A callback function invoked when an option is clicked, receiving the index of the clicked option.
 * @param className - Additional CSS classes to apply to the menu container.
 * @param props - The active option index and the option labels.
 * @returns A navigation element containing the menu buttons.
 */
const MultipleMenu = ({index = 0, listOption, click, className, ...props}: MenuProps) => {
  return (<nav {...props} className={`p-8 flex items-center gap-4 font-semibold ${className ?? ""}`}>
    {listOption.map((operation, i) => (
      <button key={i} className={`text-2xs text-violet-950  hover:bg-violet-50 p-2 rounded-md cursor-pointer hover:-translate-y-0.75 
                  transition duration-300 ease-in-out
        ${i === index ? " border-violet-600 border-b-4" : ""}
      `} onClick={() => click?.(i)}>{operation}</button>
    ))}
  </nav>)
}

export default MultipleMenu;