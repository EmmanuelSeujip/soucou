import {JSX} from "react";
import * as React from "react";


type FullButtonProps = React.ButtonHTMLAttributes<HTMLButtonElement>;

/**
 * A button component used throughout the application.
 * Renders a violet pill-shaped button without a border and a subtle lift hover effect.
 *
 * @param {FullButtonProps} props - The component props.
 * @param {string} [props.className] - Additional Tailwind or CSS classes to merge with default styles.
 * @param {React.ReactNode} [props.children] - The content displayed inside the button.
 * @returns {JSX.Element} The rendered button element.
 *
 * @example
 * <FullButton onClick={handleClick} className="mt-4">
 *   Click me
 * </FullButton>
 */
const FullButton = ({ className = "", children, ...props }: FullButtonProps): JSX.Element => {
  return (
    <button
      {...props}
      className={`bg-violet-600 text-white rounded-full px-4 py-2 flex gap-2 flex-nowrap 
                  cursor-pointer hover:bg-violet-700 hover:shadow-md hover:shadow-violet-200 hover:-translate-y-0.75 
                  transition duration-300 ease-in-out ${className}`}
    >
      {children}
    </button>
  );
};

export default FullButton;