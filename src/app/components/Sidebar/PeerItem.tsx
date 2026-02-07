type Peer = {
    name: string;
    status: string;
  };
  
  const PeerItem = ({ user }: { user: Peer }) => {
    return (
      <li className="flex items-center justify-between px-3 py-2 rounded-xl cursor-pointer transition hover:bg-white/5">
        <span className="text-sm">{user.name}</span>
  
        <span
          className="h-2 w-2 rounded-full"
          style={{
            backgroundColor:
              user.status === "online"
                ? "var(--success)"
                : "rgba(255,255,255,0.25)",
          }}
        />
      </li>
    );
  };
  
  export default PeerItem;
  