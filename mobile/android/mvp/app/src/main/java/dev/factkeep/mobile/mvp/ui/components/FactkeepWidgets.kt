package dev.factkeep.mobile.mvp.ui.components

import dev.factkeep.mobile.mvp.ui.theme.FkSpace
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsFocusedAsState
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.disabled
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.factkeep.mobile.mvp.ui.icons.FkIcon
import dev.factkeep.mobile.mvp.ui.icons.FkIconDraw
import dev.factkeep.mobile.mvp.ui.icons.fixtureIcon
import dev.factkeep.mobile.mvp.ui.theme.FkRadius
import dev.factkeep.mobile.mvp.ui.theme.FkSize
import dev.factkeep.mobile.mvp.ui.theme.FkTheme
import dev.factkeep.mobile.mvp.ui.theme.FkType

/**
 * Press + focus feedback shared by every custom interactive surface: 120 ms ease-out scale to 0.97
 * (0.985 for rows), a ripple, and a 2 dp `act` focus ring for keyboard/D-pad focus. Compose's
 * animations honour the system animator duration scale (Reduce Motion).
 */
@Composable
fun Modifier.fkClickable(
    onClick: () -> Unit,
    onClickLabel: String? = null,
    role: Role = Role.Button,
    shape: Shape = RoundedCornerShape(FkRadius.input),
    pressedScale: Float = 0.97f,
): Modifier {
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val focused by interaction.collectIsFocusedAsState()
    val scale by animateFloatAsState(
        targetValue = if (pressed) pressedScale else 1f,
        animationSpec = tween(durationMillis = 120, easing = FastOutSlowInEasing),
        label = "pressScale",
    )
    val indication = LocalIndication.current
    val ring = if (focused) FkTheme.colors.act else Color.Transparent
    return this
        .graphicsLayer {
            scaleX = scale
            scaleY = scale
        }
        .border(width = 2.dp, color = ring, shape = shape)
        .clip(shape)
        .clickable(
            interactionSource = interaction,
            indication = indication,
            onClickLabel = onClickLabel,
            role = role,
            onClick = onClick,
        )
}

@Composable
fun Modifier.fkSelectable(
    selected: Boolean,
    onClick: () -> Unit,
    role: Role,
    shape: Shape = RoundedCornerShape(FkRadius.input),
    pressedScale: Float = 0.97f,
): Modifier {
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val focused by interaction.collectIsFocusedAsState()
    val scale by animateFloatAsState(
        targetValue = if (pressed) pressedScale else 1f,
        animationSpec = tween(durationMillis = 120, easing = FastOutSlowInEasing),
        label = "pressScale",
    )
    val indication = LocalIndication.current
    val ring = if (focused) FkTheme.colors.act else Color.Transparent
    return this
        .graphicsLayer {
            scaleX = scale
            scaleY = scale
        }
        .border(width = 2.dp, color = ring, shape = shape)
        .clip(shape)
        .selectable(
            selected = selected,
            interactionSource = interaction,
            indication = indication,
            enabled = true,
            role = role,
            onClick = onClick,
        )
}

/** 48 dp icon-only button with a label (Back is the only one in the MVP). */
@Composable
fun FkIconButton(
    icon: FkIcon,
    label: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    tint: Color = FkTheme.colors.ink,
    iconSize: Dp = 18.dp,
    size: Dp = FkSize.target,
) {
    Box(
        modifier = modifier
            .size(size)
            .fkClickable(onClick = onClick, onClickLabel = label, shape = CircleShape, pressedScale = 0.96f)
            .clearAndSetSemantics {
                contentDescription = label
                role = Role.Button
            },
        contentAlignment = Alignment.Center,
    ) {
        FkIconDraw(icon = icon, tint = tint, size = iconSize)
    }
}

/** Decorative 40 dp tinted tile behind a row/tile icon. Hidden from accessibility (Canvas has no semantics). */
@Composable
fun FkIconTile(
    icon: String,
    tint: Color,
    modifier: Modifier = Modifier,
    size: Dp = FkSize.iconTile,
    iconSize: Dp = FkSize.iconTileIcon,
) {
    Box(
        modifier = modifier
            .size(size)
            .clip(RoundedCornerShape(FkRadius.tile))
            .background(tint),
        contentAlignment = Alignment.Center,
    ) {
        FkIconDraw(icon = fixtureIcon(icon), tint = FkTheme.colors.ink, size = iconSize)
    }
}

/** Static tinted chip: ink text on a tint, optional 13 dp icon. Chips are not tappable in the MVP. */
@Composable
fun FkChip(text: String, tint: Color, modifier: Modifier = Modifier, icon: FkIcon? = null) {
    Row(
        modifier = modifier
            .clip(RoundedCornerShape(FkRadius.chip))
            .background(tint)
            .padding(horizontal = 9.dp, vertical = 5.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(5.dp),
    ) {
        if (icon != null) FkIconDraw(icon = icon, tint = FkTheme.colors.ink, size = 13.dp)
        Text(text = text, style = FkType.chip, color = FkTheme.colors.ink)
    }
}

/** Kind label mapping from mobile/design/mvp.md §6.4; unknown kinds are capitalised, never invented. */
fun kindLabel(kind: String): String = when (kind.lowercase()) {
    "price" -> "Price"
    "agent" -> "Agent"
    "note" -> "Note"
    "page" -> "Page"
    "variety" -> "Variety"
    "report" -> "Report"
    else -> {
        val trimmed = kind.trim()
        if (trimmed.isEmpty()) "Page" else trimmed.replaceFirstChar { it.titlecase() }
    }
}

/** Tone mapping §6.4: Agent is teal, every other kind is neutral grey. */
@Composable
fun kindChipTone(kind: String): Color = if (kind.equals("agent", ignoreCase = true)) FkTheme.colors.teal else FkTheme.colors.grey

/** Waiting/Inbox icon tile tone: agent = teal, everything else = grey. */
@Composable
fun waitingTileTone(kind: String): Color = if (kind.equals("agent", ignoreCase = true)) FkTheme.colors.teal else FkTheme.colors.grey

/** News icon tile tone: approved news (check) = green, refused news (x) = red, others = grey. */
@Composable
fun newsTileTone(icon: String): Color = when (icon) {
    "check" -> FkTheme.colors.green
    "x" -> FkTheme.colors.red
    else -> FkTheme.colors.grey
}

/** Primary filled action: `act` fill, `on` text, 16/600, 48 dp min height, unique on its surface. */
@Composable
fun FkPrimaryButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    icon: FkIcon? = null,
) {
    Button(
        onClick = onClick,
        modifier = modifier.heightIn(min = FkSize.primaryButton),
        enabled = enabled,
        shape = RoundedCornerShape(FkRadius.button),
        colors = ButtonDefaults.buttonColors(
            containerColor = FkTheme.colors.act,
            contentColor = FkTheme.colors.on,
            disabledContainerColor = FkTheme.colors.grey,
            disabledContentColor = FkTheme.colors.soft,
        ),
        contentPadding = PaddingValues(horizontal = 18.dp, vertical = 12.dp),
    ) {
        if (icon != null) {
            FkIconDraw(icon = icon, tint = LocalContentColor.current, size = 18.dp)
            Spacer(Modifier.width(FkSpace.xs))
        }
        Text(text = text, style = FkType.button)
    }
}

/** Secondary danger action: `red` tint fill, ink text, 46 high radius 12 (round-18 addendum §3/§6). */
@Composable
fun FkDangerButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    icon: FkIcon? = FkIcon.Close,
) {
    Button(
        onClick = onClick,
        modifier = modifier.heightIn(min = FkSize.secondaryButton),
        enabled = enabled,
        shape = RoundedCornerShape(FkRadius.button),
        colors = ButtonDefaults.buttonColors(
            containerColor = FkTheme.colors.red,
            contentColor = FkTheme.colors.ink,
            disabledContainerColor = FkTheme.colors.grey,
            disabledContentColor = FkTheme.colors.soft,
        ),
        contentPadding = PaddingValues(horizontal = 14.dp, vertical = 10.dp),
    ) {
        if (icon != null) {
            FkIconDraw(icon = icon, tint = LocalContentColor.current, size = 16.dp)
            Spacer(Modifier.width(6.dp))
        }
        Text(text = text, style = FkType.buttonSmall)
    }
}

/**
 * Small danger action for a row (Devices End): red tint fill, ink text, 13.5/600, 38 high radius 10
 * inside a 44 dp touch target. One clickable node: clearAndSetSemantics puts the per-key label
 * (e.g. End writer's key) and Button role on the clickable button itself, not on a child text node,
 * so TalkBack/uiautomator see one labelled button while the row keeps its merged deviceRowLabel.
 */
@Composable
fun FkSmallDangerButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    description: String? = null,
    icon: FkIcon? = null,
) {
    val label = description ?: text
    val shape = RoundedCornerShape(FkRadius.smallButton)
    Box(
        modifier = modifier
            .heightIn(min = FkSize.quietButton)
            .then(
                if (enabled) {
                    Modifier.fkClickable(onClick = onClick, onClickLabel = label, shape = shape, pressedScale = 0.97f)
                } else {
                    Modifier
                },
            )
            .clearAndSetSemantics {
                contentDescription = label
                role = Role.Button
                if (!enabled) disabled()
            },
        contentAlignment = Alignment.Center,
    ) {
        Row(
            modifier = Modifier
                .heightIn(min = FkSize.smallDanger)
                .clip(shape)
                .background(if (enabled) FkTheme.colors.red else FkTheme.colors.grey)
                .padding(horizontal = FkSpace.sm, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (icon != null) {
                FkIconDraw(icon = icon, tint = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft, size = 14.dp)
                Spacer(Modifier.width(5.dp))
            }
            Text(
                text = text,
                style = FkType.smallButton,
                color = if (enabled) FkTheme.colors.ink else FkTheme.colors.soft,
            )
        }
    }
}

/** Secondary action: side fill, 1 px line border, ink text, 15/600, 46 high radius 12 (addendum §6). */
@Composable
fun FkSecondaryButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    icon: FkIcon? = null,
) {
    OutlinedButton(
        onClick = onClick,
        modifier = modifier.heightIn(min = FkSize.secondaryButton),
        enabled = enabled,
        shape = RoundedCornerShape(FkRadius.button),
        colors = ButtonDefaults.outlinedButtonColors(
            containerColor = FkTheme.colors.side,
            contentColor = FkTheme.colors.ink,
            disabledContentColor = FkTheme.colors.soft,
        ),
        border = BorderStroke(1.dp, FkTheme.colors.line),
        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 11.dp),
    ) {
        if (icon != null) {
            FkIconDraw(icon = icon, tint = LocalContentColor.current, size = 18.dp)
            Spacer(Modifier.width(FkSpace.xs))
        }
        Text(text = text, style = FkType.buttonSmall)
    }
}

/** Quiet action: transparent, 15/500 ink text, hover on press, 44 dp min height (48 dp touch). */
@Composable
fun FkQuietButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
) {
    TextButton(
        onClick = onClick,
        modifier = modifier.heightIn(min = FkSize.quietButton),
        enabled = enabled,
        shape = RoundedCornerShape(FkRadius.button),
        colors = ButtonDefaults.textButtonColors(
            contentColor = FkTheme.colors.ink,
            disabledContentColor = FkTheme.colors.soft,
        ),
        contentPadding = PaddingValues(horizontal = 6.dp, vertical = 8.dp),
    ) {
        Text(text = text, style = FkType.quiet, textAlign = TextAlign.Center)
    }
}

/**
 * Grouped content (round-18 addendum §1): side fill, 1 px line border, radius 16, no shadow, 16 inner
 * padding. Pass contentPadding = PaddingValues(0.dp) for full-row buttons/hairlines (rows then carry
 * their own 16 horizontal padding and dividers are inset 16).
 */
@Composable
fun FkCard(
    modifier: Modifier = Modifier,
    color: Color = FkTheme.colors.side,
    contentPadding: PaddingValues = PaddingValues(16.dp),
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        modifier = modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(FkRadius.card))
            .background(color)
            .border(1.dp, FkTheme.colors.line, RoundedCornerShape(FkRadius.card))
            .padding(contentPadding),
        content = content,
    )
}

/** Section title (17.5/700 tracking -0.2, heading semantics) with an optional trailing slot. */
@Composable
fun FkSectionHeading(
    text: String,
    modifier: Modifier = Modifier,
    trailing: (@Composable RowScope.() -> Unit)? = null,
) {
    Row(modifier = modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Text(
            text = text,
            style = FkType.section,
            color = FkTheme.colors.ink,
            modifier = Modifier.weight(1f).semantics { heading() },
        )
        if (trailing != null) trailing()
    }
}

/** The optional section-header count chip: 13/600 ink on grey, pill (round-18 addendum §1). */
@Composable
fun FkCountChip(text: String, modifier: Modifier = Modifier) {
    FkChip(text = text, tint = FkTheme.colors.grey, modifier = modifier)
}

/** 1 px decorative hairline. Inside a 16-padded card use startIndent = endIndent = 16 dp. */
@Composable
fun FkRowDivider(modifier: Modifier = Modifier, startIndent: Dp = 0.dp, endIndent: Dp = 0.dp) {
    HorizontalDivider(
        modifier = modifier.padding(start = startIndent, end = endIndent),
        thickness = 1.dp,
        color = FkTheme.colors.line,
    )
}

/** Form field with a persistent label above, 1 dp `soft` boundary, 2 dp `act` focus border, helper below. */
@Composable
fun FkTextField(
    value: String,
    onValueChange: (String) -> Unit,
    label: String,
    placeholder: String,
    modifier: Modifier = Modifier,
    singleLine: Boolean = false,
    minLines: Int = 1,
    keyboardOptions: KeyboardOptions = KeyboardOptions.Default,
    keyboardActions: KeyboardActions = KeyboardActions.Default,
    focusRequester: FocusRequester? = null,
    helper: String? = null,
    visualTransformation: VisualTransformation = VisualTransformation.None,
    enabled: Boolean = true,
) {
    Column(modifier = modifier.fillMaxWidth()) {
        Text(text = label, style = FkType.label, color = FkTheme.colors.ink)
        Spacer(Modifier.height(6.dp))
        OutlinedTextField(
            value = value,
            onValueChange = onValueChange,
            modifier = Modifier
                .fillMaxWidth()
                .then(if (focusRequester != null) Modifier.focusRequester(focusRequester) else Modifier)
                // The visible label sits above the field (design: persistent label, placeholder is a hint),
                // so associate it programmatically for screen readers: the edit box is announced as
                // "Title"/"Note"/"Key"/"Server address" instead of an unlabelled edit box.
                .semantics(mergeDescendants = true) { contentDescription = label },
            placeholder = { Text(text = placeholder, style = FkType.body, color = FkTheme.colors.soft) },
            textStyle = FkType.body,
            enabled = enabled,
            singleLine = singleLine,
            minLines = if (singleLine) 1 else minLines,
            keyboardOptions = keyboardOptions,
            keyboardActions = keyboardActions,
            visualTransformation = visualTransformation,
            shape = RoundedCornerShape(FkRadius.input),
            colors = OutlinedTextFieldDefaults.colors(
                focusedTextColor = FkTheme.colors.ink,
                unfocusedTextColor = FkTheme.colors.ink,
                focusedContainerColor = FkTheme.colors.bg,
                unfocusedContainerColor = FkTheme.colors.bg,
                disabledTextColor = FkTheme.colors.soft,
                disabledContainerColor = FkTheme.colors.bg,
                disabledBorderColor = FkTheme.colors.line,
                disabledPlaceholderColor = FkTheme.colors.soft,
                cursorColor = FkTheme.colors.act,
                focusedBorderColor = FkTheme.colors.act,
                unfocusedBorderColor = FkTheme.colors.soft,
                focusedPlaceholderColor = FkTheme.colors.soft,
                unfocusedPlaceholderColor = FkTheme.colors.soft,
            ),
        )
        if (helper != null) {
            Spacer(Modifier.height(6.dp))
            Text(text = helper, style = FkType.meta, color = FkTheme.colors.soft)
        }
    }
}

/**
 * One confirm dialog for the two irreversible demo actions (Refuse, Reset demo). Title and body are
 * read by the alert; Cancel is a quiet action and gets initial focus; the destructive confirm is
 * red-tinted. Back/outside dismiss cancels. No core event fires until Confirm.
 */
@Composable
fun FkConfirmDialog(
    title: String,
    body: String,
    confirmLabel: String,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
    confirmIcon: FkIcon = FkIcon.Close,
) {
    val cancelFocus = remember { FocusRequester() }
    LaunchedEffect(Unit) { runCatching { cancelFocus.requestFocus() } }
    AlertDialog(
        onDismissRequest = onDismiss,
        confirmButton = {
            FkDangerButton(text = confirmLabel, onClick = onConfirm, icon = confirmIcon, modifier = Modifier.padding(start = 4.dp))
        },
        dismissButton = {
            FkQuietButton(text = "Cancel", onClick = onDismiss, modifier = Modifier.focusRequester(cancelFocus))
        },
        title = { Text(text = title, style = FkType.dialogTitle, color = FkTheme.colors.ink) },
        text = { Text(text = body, style = FkType.body, color = FkTheme.colors.soft) },
        shape = RoundedCornerShape(FkRadius.sheet),
        containerColor = FkTheme.colors.side,
        titleContentColor = FkTheme.colors.ink,
        textContentColor = FkTheme.colors.soft,
    )
}

/**
 * Live refusal dialog ("What is wrong?"): the real server requires a no to say what is wrong, so the
 * Refuse button stays disabled until a non-empty reason is typed. Only then is the reason sent with
 * the refusal event. Fixture mode keeps the plain FkConfirmDialog.
 */
@Composable
fun FkReasonDialog(
    itemTitle: String,
    onConfirm: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    var reason by remember { mutableStateOf("") }
    val canSend = reason.isNotBlank()
    val reasonFocus = remember { FocusRequester() }
    LaunchedEffect(Unit) { runCatching { reasonFocus.requestFocus() } }
    AlertDialog(
        onDismissRequest = onDismiss,
        confirmButton = {
            FkDangerButton(
                text = "Refuse",
                onClick = { if (canSend) onConfirm(reason.trim()) },
                enabled = canSend,
                icon = FkIcon.Close,
                modifier = Modifier.padding(start = 4.dp),
            )
        },
        dismissButton = { FkQuietButton(text = "Cancel", onClick = onDismiss) },
        title = { Text(text = "What is wrong?", style = FkType.dialogTitle, color = FkTheme.colors.ink) },
        text = {
            Column {
                Text(
                    text = "\u201C$itemTitle\u201D will be recorded as refused. Say what is wrong so an agent can fix it.",
                    style = FkType.body,
                    color = FkTheme.colors.soft,
                )
                Spacer(Modifier.height(FkSpace.sm))
                FkTextField(
                    value = reason,
                    onValueChange = { reason = it },
                    label = "What is wrong",
                    placeholder = "Say what is wrong",
                    singleLine = false,
                    minLines = 4,
                    focusRequester = reasonFocus,
                    helper = if (canSend) "The reason is sent with your refusal." else "A reason is required before the refusal is sent.",
                )
            }
        },
        shape = RoundedCornerShape(FkRadius.sheet),
        containerColor = FkTheme.colors.side,
        titleContentColor = FkTheme.colors.ink,
        textContentColor = FkTheme.colors.soft,
    )
}

/**
 * Reusable live text-action dialog for page threads (Add a comment / Reply), modelled on
 * [FkReasonDialog]: title, short intro, a multiline labelled field with auto-focus and a helper, a
 * quiet Cancel and a primary confirm (Post / Reply) that stays disabled while the trimmed text is
 * empty. The confirm callback receives the trimmed text; the caller closes the dialog and lets the
 * core's toast report success or failure (no optimistic UI).
 */
@Composable
fun FkTextActionDialog(
    title: String,
    intro: String,
    fieldLabel: String,
    placeholder: String,
    helper: String,
    confirmLabel: String,
    onConfirm: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    var text by remember { mutableStateOf("") }
    val canSend = text.isNotBlank()
    val textFocus = remember { FocusRequester() }
    LaunchedEffect(Unit) { runCatching { textFocus.requestFocus() } }
    AlertDialog(
        onDismissRequest = onDismiss,
        confirmButton = {
            FkPrimaryButton(
                text = confirmLabel,
                onClick = { if (canSend) onConfirm(text.trim()) },
                enabled = canSend,
                modifier = Modifier.padding(start = 4.dp),
            )
        },
        dismissButton = { FkQuietButton(text = "Cancel", onClick = onDismiss) },
        title = { Text(text = title, style = FkType.dialogTitle, color = FkTheme.colors.ink) },
        text = {
            Column {
                Text(text = intro, style = FkType.body, color = FkTheme.colors.soft)
                Spacer(Modifier.height(FkSpace.sm))
                FkTextField(
                    value = text,
                    onValueChange = { text = it },
                    label = fieldLabel,
                    placeholder = placeholder,
                    singleLine = false,
                    minLines = 3,
                    focusRequester = textFocus,
                    helper = if (canSend) helper else "Write something first.",
                )
            }
        },
        shape = RoundedCornerShape(FkRadius.sheet),
        containerColor = FkTheme.colors.side,
        titleContentColor = FkTheme.colors.ink,
        textContentColor = FkTheme.colors.soft,
    )
}
