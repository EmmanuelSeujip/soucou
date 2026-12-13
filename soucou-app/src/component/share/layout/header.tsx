import BasicButton from "../ui/button/basic-button.tsx";
import FullButton from "../ui/button/full-button.tsx";


type HeaderProps = {
  title: string;
  secondTitle: string;
};

const Header = ({ title, secondTitle }: HeaderProps) => {
  return(<header className="pb-2 border-b border-violet-500 h-24 px-8 flex items-center justify-between">
    <div>
      <h1 className="text-2xl font-bold text-violet-950 ">{title}</h1>
      <h3 className="text-sm bg-white w-fit font-light text-zinc-600">{secondTitle}</h3>
    </div>
    <div className="flex items-center gap-2">
      <BasicButton>
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor"
             className="size-6">
          <path stroke-linecap="round" stroke-linejoin="round" d="M12 6v6h4.5m4.5 0a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z"/>
        </svg>
        History
      </BasicButton>
      <FullButton>
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor"
             className="size-6">
          <path stroke-linecap="round" stroke-linejoin="round"
                d="m16.862 4.487 1.687-1.688a1.875 1.875 0 1 1 2.652 2.652L6.832 19.82a4.5 4.5 0 0 1-1.897 1.13l-2.685.8.8-2.685a4.5 4.5 0 0 1 1.13-1.897L16.863 4.487Zm0 0L19.5 7.125"/>
        </svg>
        New exercice
      </FullButton>
    </div>
  </header>)
}
export default Header;