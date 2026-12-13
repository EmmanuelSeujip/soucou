import BasicButton from "../ui/button/basic-button.tsx";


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
    <div className="">
      <BasicButton>
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor"
             className="size-6">
          <path stroke-linecap="round" stroke-linejoin="round" d="M12 6v6h4.5m4.5 0a9 9 0 1 1-18 0 9 9 0 0 1 18 0Z"/>
        </svg>
        History
      </BasicButton>
    </div>
  </header>)
}
export default Header;