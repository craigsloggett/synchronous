package com.craigsloggett.synchronous

import com.craigsloggett.synchronous.engine.Engine
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

class EngineModel {
    private val engine = Engine()

    val state: StateFlow<EngineState>
        field = MutableStateFlow(EngineState(version = engine.version()))
}

data class EngineState(
    val version: String,
)
