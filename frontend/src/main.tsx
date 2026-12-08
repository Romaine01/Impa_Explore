import React from 'react'
import ReactDOM from 'react-dom/client'
import AppRoutes from './routes/Routes'
import './styles.css'
import { registerSW } from 'virtual:pwa-register'

registerSW({ immediate: true })

ReactDOM.createRoot(document.getElementById('root')!).render(<React.StrictMode><AppRoutes /></React.StrictMode>)
