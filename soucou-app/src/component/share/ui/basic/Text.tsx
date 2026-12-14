import * as React from "react";
import {JSX} from "react";

type TextProps = React.HTMLAttributes<HTMLSpanElement> & {
  children: React.ReactNode;
  className?: string;
};
/**
 * A simple text component that renders a span element with optional styling.
 *
 * @param {TextProps} props - The component props.
 * @param {string} [props.className] - Additional Tailwind or CSS classes to merge with default styles.
 * @param {React.ReactNode} [props.children] - The content displayed inside the span.
 * @returns {JSX.Element} The rendered span element.
 *
 * @example
 * <Text className="text-lg font-bold">
 *   Hello, World!
 * </Text>
 */
const Text = ({children,className, ...props}:TextProps): JSX.Element => {
  return <span className={`w-fit bg-white ${className || ""}`} {...props}>{children}</span>;
}

export default Text;