package dev.factkeep.mobile

import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.foundation.layout.size

enum class LabIconName(val label: String) {
    Menu("menu"), Back("back"), Forward("forward"), Sun("sun"), Plus("plus"),
}

@Composable
fun LabIcon(name: LabIconName, size: Dp, tint: Color) {
    Canvas(modifier = Modifier.size(size)) {
        val s = this.size.minDimension / 24f
        val stroke = Stroke(width = 1.6f * s, cap = StrokeCap.Round)
        fun line(x1: Float, y1: Float, x2: Float, y2: Float) = drawLine(tint, Offset(x1 * s, y1 * s), Offset(x2 * s, y2 * s), strokeWidth = 1.6f * s, cap = StrokeCap.Round)
        when (name) {
            LabIconName.Menu -> { line(4f,5f,20f,5f); line(20f,5f,20f,19f); line(20f,19f,4f,19f); line(4f,19f,4f,5f); line(9f,5f,9f,19f) }
            LabIconName.Back -> { line(15f,5f,8f,12f); line(8f,12f,15f,19f) }
            LabIconName.Forward -> { line(9f,5f,16f,12f); line(16f,12f,9f,19f) }
            LabIconName.Sun -> {
                drawCircle(tint, radius = 4f * s, center = Offset(12f * s, 12f * s), style = Stroke(1.6f * s))
                line(12f,3f,12f,5f); line(12f,19f,12f,21f); line(3f,12f,5f,12f); line(19f,12f,21f,12f)
                line(5.6f,5.6f,7.1f,7.1f); line(16.9f,16.9f,18.4f,18.4f); line(5.6f,18.4f,7.1f,16.9f); line(16.9f,7.1f,18.4f,5.6f)
            }
            LabIconName.Plus -> { line(12f,5f,12f,19f); line(5f,12f,19f,12f) }
        }
    }
}
