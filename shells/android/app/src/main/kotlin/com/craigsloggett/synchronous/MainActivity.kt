package com.craigsloggett.synchronous

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()

        val engine = (application as SynchronousApplication).engine
        setContent {
            SynchronousTheme {
                SynchronousScreen(engine)
            }
        }
    }
}
