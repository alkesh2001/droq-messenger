const Header = () => {
    return (
      <>
        <header className="h-14 px-4 flex items-center justify-between glass">
          <span className="text-sm font-medium">LAN Messenger</span>
          <span className="text-xs text-muted">Local Network</span>
        </header>
        <div className="h-px separator" />
      </>
    );
  };
  
  export default Header;
  