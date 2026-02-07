import AppLoader from "../components/loading/AppLoader";
import HomePage from "../pages/HomePage";
import useAppInit from "./useAppInit";

const AppInit = () =>{
    const {isLoading} = useAppInit();
    console.log(isLoading,'sjdfk')
    if(isLoading){
        <AppLoader/>
    }

    return <HomePage/>
}

export default AppInit;