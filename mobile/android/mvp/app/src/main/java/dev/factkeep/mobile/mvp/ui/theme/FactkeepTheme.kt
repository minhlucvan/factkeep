package dev.factkeep.mobile.mvp.ui.theme

import android.app.Activity
import android.content.Context
import android.content.ContextWrapper
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Shapes
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.unit.dp
import androidx.core.view.WindowCompat

val LocalFkPalette = staticCompositionLocalOf { FkLightPalette }

/** Reads the Factkeep tokens from any composable: `FkTheme.colors.ink`. */
object FkTheme {
    val colors: FkPalette
        @Composable @ReadOnlyComposable get() = LocalFkPalette.current
}

private val FkTypography = Typography(
    displaySmall = FkType.greeting,
    headlineSmall = FkType.detailTitle,
    titleLarge = FkType.section,
    titleMedium = FkType.rowTitle,
    bodyLarge = FkType.body,
    bodyMedium = FkType.action,
    bodySmall = FkType.meta,
    labelLarge = FkType.buttonSmall,
    labelMedium = FkType.chip,
    labelSmall = FkType.tab,
)

private val FkShapes = Shapes(
    extraSmall = RoundedCornerShape(8.dp),
    small = RoundedCornerShape(10.dp),
    medium = RoundedCornerShape(12.dp),
    large = RoundedCornerShape(18.dp),
    extraLarge = RoundedCornerShape(24.dp),
)

/**
 * Follows the system light/dark appearance (no in-app theme switch in the MVP). System animations
 * and this theme's Compose transitions honour the system animator duration scale automatically.
 */
@Composable
fun FactkeepTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit,
) {
    val palette = if (darkTheme) FkDarkPalette else FkLightPalette
    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            view.context.findActivity()?.window?.let { window ->
                val controller = WindowCompat.getInsetsController(window, view)
                controller.isAppearanceLightStatusBars = !darkTheme
                controller.isAppearanceLightNavigationBars = !darkTheme
            }
        }
    }
    CompositionLocalProvider(LocalFkPalette provides palette) {
        MaterialTheme(
            colorScheme = if (darkTheme) scheme(palette, dark = true) else scheme(palette, dark = false),
            typography = FkTypography,
            shapes = FkShapes,
            content = content,
        )
    }
}

private fun scheme(p: FkPalette, dark: Boolean) = if (dark) {
    darkColorScheme(
        primary = p.act,
        onPrimary = p.on,
        primaryContainer = p.sel,
        onPrimaryContainer = p.ink,
        secondary = p.ink,
        onSecondary = p.bg,
        secondaryContainer = p.grey,
        onSecondaryContainer = p.ink,
        tertiary = p.ink,
        onTertiary = p.bg,
        tertiaryContainer = p.teal,
        onTertiaryContainer = p.ink,
        background = p.bg,
        onBackground = p.ink,
        surface = p.bg,
        onSurface = p.ink,
        surfaceVariant = p.side,
        onSurfaceVariant = p.soft,
        outline = p.soft,
        outlineVariant = p.line,
        error = p.red,
        onError = p.ink,
        errorContainer = p.red,
        onErrorContainer = p.ink,
    )
} else {
    lightColorScheme(
        primary = p.act,
        onPrimary = p.on,
        primaryContainer = p.sel,
        onPrimaryContainer = p.ink,
        secondary = p.ink,
        onSecondary = p.bg,
        secondaryContainer = p.grey,
        onSecondaryContainer = p.ink,
        tertiary = p.ink,
        onTertiary = p.bg,
        tertiaryContainer = p.teal,
        onTertiaryContainer = p.ink,
        background = p.bg,
        onBackground = p.ink,
        surface = p.bg,
        onSurface = p.ink,
        surfaceVariant = p.side,
        onSurfaceVariant = p.soft,
        outline = p.soft,
        outlineVariant = p.line,
        error = p.red,
        onError = p.ink,
        errorContainer = p.red,
        onErrorContainer = p.ink,
    )
}

private tailrec fun Context.findActivity(): Activity? = when (this) {
    is Activity -> this
    is ContextWrapper -> baseContext.findActivity()
    else -> null
}
