use crate::router::Route;
use yew::prelude::*;
use yew_router::prelude::*;

#[component]
pub fn RegisterSuccessPage() -> Html {
    html! {
        <div class="min-h-screen bg-gray-950 flex items-center justify-center p-4">
            <div class="max-w-md w-full bg-gray-900 border border-gray-800 rounded-3xl p-8 shadow-2xl text-center space-y-6 animate-in zoom-in-95 duration-300">
                <div class="w-20 h-20 bg-green-500/10 border border-green-500/20 rounded-full flex items-center justify-center mx-auto shadow-[0_0_30px_rgba(34,197,94,0.1)]">
                    <svg class="w-10 h-10 text-green-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="3" d="M5 13l4 4L19 7" />
                    </svg>
                </div>

                <div class="space-y-2">
                    <h1 class="text-3xl font-black text-white tracking-tight">{"Registration Successful!"}</h1>
                    <p class="text-gray-400 font-medium">
                        {"Your account has been created. You can now access the security subsystem."}
                    </p>
                </div>

                <div class="pt-4">
                    <Link<Route> to={Route::Login} classes="block w-full py-4 bg-blue-600 hover:bg-blue-500 text-white rounded-2xl font-black transition-all shadow-lg shadow-blue-900/30 active:scale-[0.98]">
                        {"Continue to Login"}
                    </Link<Route>>
                </div>

                <p class="text-xs text-gray-600 uppercase tracking-widest font-black">
                    {"Secure Access Enabled"}
                </p>
            </div>
        </div>
    }
}
