package com.craigsloggett.synchronous

import android.app.Application

class SynchronousApplication : Application() {
    val engine: EngineModel by lazy { EngineModel() }
}
