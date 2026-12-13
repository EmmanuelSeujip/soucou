import {OPERATION_CONST} from "../../../../constant/operation.constant.ts";


type OperationMenuProps = {
  index: number;
};
const OperationMenu = ({index=0}:OperationMenuProps) => {
  return (<nav className="p-8">
    {OPERATION_CONST.map((operation, i) => (
      <button key={i} className={i === index ? "bg-violet-600" : "bg-gray-200"}>{operation}</button>
    ))}
  </nav>)
}

export default OperationMenu;