import {OPERATION_CONST} from "../../../../constant/operation.constant.ts";


type OperationMenuProps = {
  index: number;
};
const OperationMenu = ({index=0}:OperationMenuProps) => {
  return (<nav className="p-8 flex items-center gap-4">
    {OPERATION_CONST.map((operation, i) => (
      <button key={i} className={`text-2xs text-violet-950  hover:bg-violet-50 p-2 rounded-md cursor-pointer hover:-translate-y-0.75 
                  transition duration-300 ease-in-out
        ${i === index ? " border-violet-600 border-b-4" : ""}
      `}>{operation}</button>
    ))}
  </nav>)
}

export default OperationMenu;