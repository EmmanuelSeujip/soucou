import FullButton from "../share/ui/button/full-button.tsx";
import * as React from "react";
import Text from "../share/ui/basic/Text.tsx";

type ExpressionViewProps = {
  indication: string;
  children:React.ReactNode
}
const ExpressionView = ({indication,children}:ExpressionViewProps) => {
  const onChange=()=>{}
  return (<section className="flex flex-col gap-2 rounded border border-violet-400 shadow shadow-violet-200 p-2">
    <div className="flex justify-between items-center ">
      <Text>Expression</Text>
      <div className="px-2 py-1 text-violet-700 font-semibold bg-violet-200 rounded-full text-xs">{indication} </div>
    </div>
    <div className="text-3xl my-4">
      {children}
    </div>
    <div className="flex items-center justify-end gap-4">
      <label
        className="border border-violet-600 rounded-full px-4 py-2 inline-flex items-center gap-2 bg-white cursor-pointer hover:bg-violet-50 hover:shadow-md hover:shadow-violet-200 hover:-translate-y-0.75 transition duration-300 ease-in-out">
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor"
             className="w-5 h-5 text-violet-600">
          <path stroke-linecap="round" stroke-linejoin="round"
                d="M6.827 6.175A2.31 2.31 0 0 1 5.186 7.23c-.38.054-.757.112-1.134.175C2.999 7.58 2.25 8.507 2.25 9.574V18a2.25 2.25 0 0 0 2.25 2.25h15A2.25 2.25 0 0 0 21.75 18V9.574c0-1.067-.75-1.994-1.802-2.169a47.865 47.865 0 0 0-1.134-.175 2.31 2.31 0 0 1-1.64-1.055l-.822-1.316a2.192 2.192 0 0 0-1.736-1.039 48.774 48.774 0 0 0-5.232 0 2.192 2.192 0 0 0-1.736 1.039l-.821 1.316Z"/>
          <path stroke-linecap="round" stroke-linejoin="round"
                d="M16.5 12.75a4.5 4.5 0 1 1-9 0 4.5 4.5 0 0 1 9 0ZM18.75 10.5h.008v.008h-.008V10.5Z"/>
        </svg>
        <span>Photo</span>

        <input
          type="file"
          accept="image/*"
          capture="environment"
          onChange={onChange}
          className="hidden"
        />
      </label>
      <FullButton> Résoudre </FullButton>
    </div>
  </section>)
}

export default ExpressionView