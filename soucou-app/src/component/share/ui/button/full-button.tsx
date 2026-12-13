import {JSX} from "react";
import * as React from "react";

type BasicButtonProps = React.ButtonHTMLAttributes<HTMLButtonElement>;
const FullButton = ({ className = "", children, ...props }: BasicButtonProps): JSX.Element => {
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