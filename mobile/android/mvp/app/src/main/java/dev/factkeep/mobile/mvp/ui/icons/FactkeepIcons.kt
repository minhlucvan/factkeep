package dev.factkeep.mobile.mvp.ui.icons

import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * One 24x24 stroke family (1.6 stroke, round caps/joins) matching the web `.i` icons and the
 * mobile/design/mvp.md §5.5 inventory. Missing from the fixture's icon strings? `fixtureIcon`
 * falls back to [FkIcon.Page] rather than crashing. Icons are decorative: no semantics here; the
 * labelled control around them carries the contentDescription.
 */
enum class FkIcon {
    Sun, Back, Forward, Document, Pencil, Sprout, Leaf, Agents, Page, Folder,
    Check, Close, Plus, Clock, Tray, Sliders, Info, Warning, ChevronRight, Restore, Logout, Search, Journal, Graph, Members, Trust,
    Lock, Key, Globe,
}

@Composable
fun FkIconDraw(icon: FkIcon, tint: Color, modifier: Modifier = Modifier, size: Dp = 24.dp) {
    Canvas(modifier = modifier.size(size)) { drawFkIcon(icon, tint) }
}

/** Maps the fixture's icon strings (and the core's `check`/`x`) to the vector family. */
fun fixtureIcon(name: String): FkIcon = when (name) {
    "document" -> FkIcon.Document
    "pencil" -> FkIcon.Pencil
    "sprout" -> FkIcon.Sprout
    "leaf" -> FkIcon.Leaf
    "agents" -> FkIcon.Agents
    "page" -> FkIcon.Page
    "folder" -> FkIcon.Folder
    "check" -> FkIcon.Check
    "x" -> FkIcon.Close
    "sun" -> FkIcon.Sun
    "clock" -> FkIcon.Clock
    else -> FkIcon.Page
}

fun DrawScope.drawFkIcon(icon: FkIcon, tint: Color) {
    val unit = size.minDimension / 24f
    val strokeWidth = 1.6f * unit
    val stroke = Stroke(width = strokeWidth, cap = StrokeCap.Round, join = StrokeJoin.Round)

    fun line(x1: Float, y1: Float, x2: Float, y2: Float) =
        drawLine(tint, Offset(x1 * unit, y1 * unit), Offset(x2 * unit, y2 * unit), strokeWidth = strokeWidth, cap = StrokeCap.Round)

    fun circle(cx: Float, cy: Float, radius: Float) =
        drawCircle(tint, radius = radius * unit, center = Offset(cx * unit, cy * unit), style = stroke)

    fun dot(cx: Float, cy: Float, radius: Float = 1.1f) =
        drawCircle(tint, radius = radius * unit, center = Offset(cx * unit, cy * unit), style = Fill)

    fun box(x: Float, y: Float, w: Float, h: Float, radius: Float = 0f) =
        drawRoundRect(
            tint,
            topLeft = Offset(x * unit, y * unit),
            size = Size(w * unit, h * unit),
            cornerRadius = CornerRadius(radius * unit),
            style = stroke,
        )

    // Paths are authored in the same 0..24 unit grid as line/circle/box; draw them through the
    // same unit scale (round-18 follow-up: previously they were drawn in raw pixels, so the outline
    // part of Document/Pencil/Leaf/Lock/Trust/etc. shrank into the top-left corner).
    fun path(build: Path.() -> Unit) = withTransform({
        scale(unit, unit, pivot = Offset.Zero)
    }) {
        drawPath(Path().apply(build), tint, style = Stroke(width = 1.6f, cap = StrokeCap.Round, join = StrokeJoin.Round))
    }

    when (icon) {
        FkIcon.Sun -> {
            circle(12f, 12f, 4.2f)
            line(12f, 2.8f, 12f, 5.2f); line(12f, 18.8f, 12f, 21.2f)
            line(2.8f, 12f, 5.2f, 12f); line(18.8f, 12f, 21.2f, 12f)
            line(5.5f, 5.5f, 7.2f, 7.2f); line(16.8f, 16.8f, 18.5f, 18.5f)
            line(5.5f, 18.5f, 7.2f, 16.8f); line(16.8f, 7.2f, 18.5f, 5.5f)
        }
        FkIcon.Back -> { line(15f, 5f, 8f, 12f); line(8f, 12f, 15f, 19f) }
        FkIcon.Forward, FkIcon.ChevronRight -> { line(9f, 5f, 16f, 12f); line(16f, 12f, 9f, 19f) }
        FkIcon.Document -> {
            path {
                moveTo(6f, 3f); lineTo(14f, 3f); lineTo(19f, 8f); lineTo(19f, 21f); lineTo(6f, 21f); close()
            }
            line(14f, 3f, 14f, 8f); line(14f, 8f, 19f, 8f)
            line(9f, 12.5f, 16f, 12.5f); line(9f, 16.5f, 14f, 16.5f)
        }
        FkIcon.Pencil -> {
            path {
                moveTo(4f, 20f); lineTo(4f, 16.5f); lineTo(15.5f, 5f); lineTo(19f, 8.5f); lineTo(7.5f, 20f); close()
            }
            line(13.5f, 7f, 17f, 10.5f); line(4f, 16.5f, 7.5f, 20f)
        }
        FkIcon.Sprout -> {
            line(12f, 21f, 12f, 11.5f)
            path {
                moveTo(12f, 13.5f); cubicTo(8f, 13.5f, 5f, 11.5f, 5f, 7f);
                cubicTo(9f, 7f, 12f, 9f, 12f, 13.5f); close()
            }
            path {
                moveTo(12f, 10.5f); cubicTo(12f, 6.5f, 15f, 4.5f, 19f, 4.5f);
                cubicTo(19f, 8.5f, 16f, 10.5f, 12f, 10.5f); close()
            }
        }
        FkIcon.Leaf -> {
            path {
                moveTo(5f, 19f); cubicTo(5f, 10f, 10f, 5f, 20f, 4f); cubicTo(20f, 14f, 14f, 19f, 5f, 19f); close()
            }
            line(5f, 19f, 14f, 10f); line(9f, 15f, 9f, 12f); line(12.5f, 11.5f, 15.5f, 11.5f)
        }
        FkIcon.Agents -> {
            circle(8.5f, 8f, 2.6f)
            path {
                moveTo(3.5f, 19.5f); cubicTo(3.5f, 15.6f, 5.6f, 13.8f, 8.5f, 13.8f);
                cubicTo(11.4f, 13.8f, 13.5f, 15.6f, 13.5f, 19.5f)
            }
            circle(16.5f, 9f, 2.2f)
            path {
                moveTo(13.8f, 19f); cubicTo(14.1f, 15.8f, 15.4f, 14.2f, 17.3f, 14.2f);
                cubicTo(19.6f, 14.2f, 20.8f, 15.9f, 20.8f, 19f)
            }
        }
        FkIcon.Page -> {
            box(5f, 3.5f, 14f, 17f, 2f)
            line(8.5f, 8f, 15.5f, 8f); line(8.5f, 12f, 15.5f, 12f); line(8.5f, 16f, 13f, 16f)
        }
        FkIcon.Folder -> {
            path {
                moveTo(3.5f, 6.5f); lineTo(9.3f, 6.5f); lineTo(11.3f, 8.8f); lineTo(20.5f, 8.8f);
                lineTo(20.5f, 19.5f); lineTo(3.5f, 19.5f); close()
            }
        }
        FkIcon.Check -> { line(5f, 12.5f, 10f, 17.5f); line(10f, 17.5f, 19f, 7f) }
        FkIcon.Close -> { line(6f, 6f, 18f, 18f); line(18f, 6f, 6f, 18f) }
        FkIcon.Plus -> { line(12f, 5f, 12f, 19f); line(5f, 12f, 19f, 12f) }
        FkIcon.Clock -> { circle(12f, 12f, 8.5f); line(12f, 7.2f, 12f, 12f); line(12f, 12f, 15.6f, 14.2f) }
        FkIcon.Tray -> {
            path {
                moveTo(4f, 13.5f); lineTo(7f, 5.5f); lineTo(17f, 5.5f); lineTo(20f, 13.5f);
                lineTo(20f, 19f); lineTo(4f, 19f); close()
            }
            line(4f, 13.5f, 9.5f, 13.5f); line(9.5f, 13.5f, 10.8f, 16f); line(10.8f, 16f, 13.2f, 16f)
            line(13.2f, 16f, 14.5f, 13.5f); line(14.5f, 13.5f, 20f, 13.5f)
        }
        FkIcon.Sliders -> {
            line(4f, 7f, 20f, 7f); line(4f, 12f, 20f, 12f); line(4f, 17f, 20f, 17f)
            dot(9f, 7f, 2.4f); dot(15f, 12f, 2.4f); dot(8f, 17f, 2.4f)
        }
        FkIcon.Info -> { circle(12f, 12f, 8.5f); line(12f, 11f, 12f, 16.5f); dot(12f, 7.8f) }
        FkIcon.Warning -> {
            path { moveTo(12f, 4f); lineTo(21f, 19.5f); lineTo(3f, 19.5f); close() }
            line(12f, 9.5f, 12f, 14f); dot(12f, 16.8f)
        }
        FkIcon.Restore -> {
            drawArc(
                color = tint,
                startAngle = -70f,
                sweepAngle = 300f,
                useCenter = false,
                topLeft = Offset(4f * unit, 4f * unit),
                size = Size(16f * unit, 16f * unit),
                style = stroke,
            )
            line(14.7f, 4.5f, 11.2f, 4.5f); line(14.7f, 4.5f, 14.7f, 8f)
        }
        FkIcon.Logout -> {
            path { moveTo(10f, 4f); lineTo(5f, 4f); lineTo(5f, 20f); lineTo(10f, 20f) }
            line(9f, 12f, 20f, 12f); line(16f, 8f, 20f, 12f); line(20f, 12f, 16f, 16f)
        }
        FkIcon.Search -> {
            circle(11f, 11f, 6.2f)
            line(15.7f, 15.7f, 20f, 20f)
        }
        FkIcon.Journal -> {
            // A clock with a circular arrow: history / what happened.
            drawArc(
                color = tint,
                startAngle = -70f,
                sweepAngle = 300f,
                useCenter = false,
                topLeft = Offset(4f * unit, 4f * unit),
                size = Size(16f * unit, 16f * unit),
                style = stroke,
            )
            line(14.7f, 4.5f, 11.2f, 4.5f); line(14.7f, 4.5f, 14.7f, 8f)
            line(12f, 8.2f, 12f, 12.6f); line(12f, 12.6f, 15.2f, 14.3f)
        }
        FkIcon.Graph -> {
            // Nodes joined to one root: a small graph / hierarchy.
            circle(12f, 5.6f, 2.4f); circle(5.6f, 18.4f, 2.4f); circle(18.4f, 18.4f, 2.4f)
            line(10.4f, 7.3f, 7.2f, 16.3f); line(13.6f, 7.3f, 16.8f, 16.3f)
        }
        FkIcon.Members -> {
            // Two people: a front head and shoulders, and a second head and shoulder behind.
            circle(9.2f, 8.4f, 3.1f)
            drawArc(
                color = tint, startAngle = 180f, sweepAngle = 180f, useCenter = false,
                topLeft = Offset(3.4f * unit, 13.2f * unit), size = Size(11.6f * unit, 9.4f * unit), style = stroke,
            )
            circle(17.2f, 9.2f, 2.5f)
            drawArc(
                color = tint, startAngle = 180f, sweepAngle = 180f, useCenter = false,
                topLeft = Offset(13.6f * unit, 14.0f * unit), size = Size(8.4f * unit, 8.8f * unit), style = stroke,
            )
        }
        FkIcon.Trust -> {
            // A shield with a check: who may say yes / what always needs a person.
            path {
                moveTo(12f, 3.2f); lineTo(19.4f, 5.9f); lineTo(19.4f, 12f); lineTo(16.8f, 16.7f)
                lineTo(12f, 20.7f); lineTo(7.2f, 16.7f); lineTo(4.6f, 12f); lineTo(4.6f, 5.9f); close()
            }
            path { moveTo(8.6f, 11.6f); lineTo(11f, 14.1f); lineTo(15.4f, 9.4f) }
        }
        FkIcon.Lock -> {
            // A padlock: This device tile, helper note, and other-key rows.
            path { moveTo(5.6f, 10.6f); lineTo(18.4f, 10.6f); lineTo(18.4f, 20f); lineTo(5.6f, 20f); close() }
            drawArc(
                color = tint, startAngle = 180f, sweepAngle = 180f, useCenter = false,
                topLeft = Offset(8f * unit, 4.6f * unit), size = Size(8f * unit, 8.8f * unit), style = stroke,
            )
            line(8f, 8.4f, 8f, 10.6f); line(16f, 8.4f, 16f, 10.6f); dot(12f, 15f, 1.5f)
        }
        FkIcon.Key -> {
            // A key: round bow, shaft and two teeth.
            circle(7.6f, 12f, 3.4f); line(11f, 12f, 20.4f, 12f)
            line(17.2f, 12f, 17.2f, 15.4f); line(20.4f, 12f, 20.4f, 14.8f)
        }
        FkIcon.Globe -> {
            // A globe: the server/workspace rows.
            circle(12f, 12f, 8.4f); line(3.6f, 12f, 20.4f, 12f)
            drawOval(
                color = tint, topLeft = Offset(8f * unit, 3.6f * unit), size = Size(8f * unit, 16.8f * unit), style = stroke,
            )
        }
    }
}
