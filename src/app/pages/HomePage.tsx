import Header from "../components/Header";
import Sidebar from "../components/Sidebar/Sidebar";

const HomePage = () => {
  return (
    <div
      className="h-screen w-screen flex flex-col"
      style={{ backgroundColor: "var(--bg)", color: "var(--text)" }}
    >
      <Header />

      <div className="flex flex-1 overflow-hidden">
        <Sidebar />

        <main className="flex-1 flex items-center justify-center opacity-60">
          Select a peer to start a conversation
        </main>
      </div>
    </div>
  );
};

export default HomePage;
