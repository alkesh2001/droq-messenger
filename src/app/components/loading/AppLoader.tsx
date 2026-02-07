
const AppLoader = ()=>{
return (
    <div className="h-screen w-screen bg-black flex flex-col items-center justify-center select-none">
      
      {/* App Name */}
      <h1 className="text-3xl font-bold text-white tracking-wide">
        LAN Messenger
      </h1>

      {/* Subtitle */}
      <p className="mt-2 text-sm text-gray-400">
        Initializing secure local network…
      </p>

      {/* Loader */}
      <div className="mt-6 flex gap-2">
        <span className="h-2 w-2 bg-white rounded-full animate-bounce [animation-delay:-0.3s]" />
        <span className="h-2 w-2 bg-white rounded-full animate-bounce [animation-delay:-0.15s]" />
        <span className="h-2 w-2 bg-white rounded-full animate-bounce" />
      </div>

    </div>

)
}


export default AppLoader;