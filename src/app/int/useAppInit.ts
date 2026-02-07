import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";


const useAppInit = ()=>{
    const [isLoading , setIsLoading] = useState<boolean>(true);

    const init = async ()=>{
        try {
            await invoke("start_discovery");

            const init = setTimeout(()=>{
                setIsLoading(false);
            },10000)
    
            return ()=> clearTimeout(init);
        } catch (error) {
            console.log(error,'sdfskln')
        }
    }
    useEffect(()=>{
        init();
    },[]);

    return {isLoading}
}

export default useAppInit;