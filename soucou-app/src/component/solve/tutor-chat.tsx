import MultipleMenu from "../share/ui/menu/multiple-menu.tsx";

const TutorChat = () => {
  const MENU=["Explain", "Understand"]
  return(<section>
    <MultipleMenu index={0} listOption={MENU}/>

  </section>)
}

export default TutorChat;