

type HeaderProps = {
  title: string;
  secondTitle: string;
};

const Header = ({ title, secondTitle }: HeaderProps) => {
  return(<header>
    <div>
      <h1>{title}</h1>
      <h3>{secondTitle}</h3>
    </div>
  </header>)
}
export default Header;