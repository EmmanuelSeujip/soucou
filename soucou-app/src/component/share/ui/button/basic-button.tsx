import * as React from "react";
import {JSX} from "react";

type BasicButtonProps = React.ButtonHTMLAttributes<HTMLButtonElement>;

/**
 * A basic button component used throughout the application.
 * Renders a white pill-shaped button with a violet border and a subtle lift hover effect.
 *
 * @param {BasicButtonProps} props - The component props.
 * @param {string} [props.className] - Additional Tailwind or CSS classes to merge with default styles.
 * @param {React.ReactNode} [props.children] - The content displayed inside the button.
 * @returns {JSX.Element} The rendered button element.
 *
 * @example
 * <BasicButton onClick={handleClick} className="mt-4">
 *   Click me
 * </BasicButton>
 */
const BasicButton = ({ className = "", children, ...props }: BasicButtonProps): JSX.Element => {
  return (
    <button
      {...props}
      className={`border border-violet-600 rounded-full px-4 py-2 flex gap-2 flex-nowrap bg-white 
                  cursor-pointer hover:bg-violet-50 hover:shadow-md hover:shadow-violet-200 hover:-translate-y-0.75 
                  transition duration-300 ease-in-out ${className}`}
    >
      {children}
    </button>
  );
};

export default BasicButton;
