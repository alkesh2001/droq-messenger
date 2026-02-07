import PeerItem from "./PeerItem";

const USERS = [
  { id: 1, name: "Alkesh", status: "online" },
  { id: 2, name: "Rahul", status: "offline" },
  { id: 3, name: "Dev-PC", status: "online" },
];

const PeerList = () => {
  return (
    <>
      <h2 className="text-[11px] uppercase mb-3 text-muted tracking-wide">
        Peers
      </h2>

      <ul className="space-y-1">
        {USERS.map((user) => (
          <PeerItem key={user.id} user={user} />
        ))}
      </ul>
    </>
  );
};

export default PeerList;
