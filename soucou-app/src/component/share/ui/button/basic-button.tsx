import * as React from "react";

type BasicButtonProps = React.ButtonHTMLAttributes<HTMLButtonElement>;

const BasicButton = ({className, children, ...props }: BasicButtonProps) => {
  return (
    <button {...props} className={`border border-violet-600 rounded-full px-4 py-2 flex gap-2 flex-nowrap bg-white 
                                   cursor-pointer hover:bg-violet-50 hover:shadow-md hover:shadow-violet-200 hover:-translate-y-0.75 
                                   transition duration-300 easing-in-out 
     ${className}`}>
      {children}
    </button>
  )
}

export default BasicButton;