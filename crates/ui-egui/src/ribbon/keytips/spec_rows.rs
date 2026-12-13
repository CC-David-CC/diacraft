//! The key tables, typed here once from the spec so that a test can read them against `spec.rs`.
//!
//! Each tab is its label and its groups; each group its caption, the key of the group itself (`""`: none) and its controls with their keys (`""`: the spec marks the
//! letter unknown, so the control takes none until a later measurement). The launchers are among the controls of their group.

/// A group's caption, its own key, and its controls with their keys.
pub(super) type Group = (&'static str, &'static str, &'static [(&'static str, &'static str)]);

/// The tables of each tab that the spec gives letters or marks unknown.
#[rustfmt::skip]
pub(super) const TABS: &[(&str, &[Group])] = &[
    ("Home", &[
        ("Clipboard", "ZL", &[("PasteMenu", "V"), ("Cut", "X"), ("Copy", "C"), ("FormatPainter", "FP")]),
        ("Font", "ZF", &[("Font", "FF"), ("FontSize", "FS"), ("FontSizeIncrease", "FG"), ("FontSizeDecrease", "FK"), ("Bold", "1"), ("Italic", "2"), ("Underline", "3"), ("Strikethrough", "4"), ("ChangeCaseDialogClassic", "5"), ("FontColorGallery", "FC"), ("FontDialog", "FN")]),
        ("Paragraph", "ZP", &[("TextAlignTop", "AT"), ("TextAlignMiddle", "AM"), ("TextAlignBottom", "AB"), ("Bullets", "U"), ("TextRotate90Degrees", "R"), ("TextDirectionLeftToRight", "AD"), ("TextDirectionRightToLeft", "AK"), ("AlignLeft", "AL"), ("AlignCenter", "AC"), ("AlignRight", "AR"), ("AlignJustify", "AJ"), ("TextDirectionVertical", "AV"), ("IndentDecreaseWord", "AO"), ("IndentIncreaseWord", "AI"), ("ParagraphDialog", "G")]),
        ("Tools", "ZO", &[("PointerTool", "P"), ("ConnectorTool", "H"), ("TextTool", "T"), ("DrawingToolsMenu", "D"), ("ConnectionPointTool", "K"), ("TextBlockTool", "B")]),
        ("Shape Styles", "ZY", &[("ShapeStylesGallery", "SS"), ("FillColorGallery", "I"), ("LineColorGallery", "L"), ("ShapeEffectsMenu", "SE"), ("ObjectFormatDialog", "SP")]),
        ("Arrange", "ZA", &[("AlignGallery", "AS"), ("PositionMenu", "O"), ("ObjectBringToFrontMenu", "AF"), ("ObjectSendToBackMenu", "AE"), ("ObjectsGroupMenu", "AG")]),
        ("Editing", "ZN", &[("ReplaceShape", "N"), ("FindMenu", "FD"), ("LayersMenu", "M"), ("SelectMenu", "E")]),
    ]),
    ("Insert", &[
        ("Pages", "ZP", &[("BlankPageInsertMenu", "N1")]),
        ("Illustrations", "ZI", &[("FlyoutAnchorInsertPictures", "P"), ("IconInsertFromFile", "NS"), ("ChartInsert", "C"), ("CadDrawing", "D")]),
        ("Diagram Parts", "ZD", &[("ContainerGallery", "O"), ("CalloutGallery", "A"), ("QuickConnectorTool", "Q")]),
        ("Links", "ZL", &[("HyperlinkInsert", "H")]),
        ("Text", "ZT", &[("TextBoxInsertMenu", "X"), ("ScreenTip", "S"), ("OleObjectctInsert", "J"), ("FieldInsert", "T"), ("SymbolInsertGallery", "U")]),
    ]),
    ("Draw", &[
        ("Tools", "ZT", &[("DrawSelectTool", "P"), ("FingerPaintingMode", "W"), ("InkEraser", "E"), ("LassoSelect", "L")]),
        ("Pens", "ZP", &[("PensGallery", "G"), ("InkColorPicker", "C"), ("LineThickness", "T1")]),
        ("Create", "ZC", &[("InkShapeClose", "S"), ("InkAutoCreateShapes", "A"), ("DrawConvertInkToGeometry", "I")]),
        ("Convert", "ZO", &[("DrawConvertInkToText", "T2")]),
        ("Shape Operations", "ZS", &[("DrawShapeOperations", "O")]),
    ]),
    ("Design", &[
        ("Page Setup", "ZS", &[("PageOrientation", "O"), ("PageSize", "SZ"), ("AutoSizePage", "A"), ("PageSetupDialog", "SP")]),
        ("Themes", "ZT", &[("ThemesGallery", "H")]),
        ("Variants", "ZP", &[("ThemeVariantsGallery", "V")]),
        ("Backgrounds", "ZB", &[("BackgroundsGallery", "B"), ("BordersAndTitlesGallery", "D"), ("PageSetupPageDialog", "SB")]),
        ("Layout", "ZL", &[("PageRelayoutGallery", "R"), ("ConnectorsGallery", "C"), ("PageSetupLayoutAndRoutingDialog", "LR")]),
    ]),
    ("Data", &[
        ("Create from Data", "ZC", &[("AttachDataSource", "C3")]),
        ("External Data", "ZE", &[("QuickDataLinkDataToShapes", "Q"), ("DataLinkDataToShapes", "I1"), ("RefreshMenu", "R")]),
        ("Data Graphics", "ZG", &[("DataGraphicCalloutsGallery", "D1"), ("DataGraphicPosition", "Y"), ("DataGraphicsConfigure", "C1"), ("SmartSpace", "S")]),
        ("Display Data", "ZD", &[("LegendInsertGallery", "I2")]),
        ("Show/Hide", "ZS", &[("ShapeDataWindow", "H"), ("ExternalDataWindow", "E"), ("DataOptionsPane", "F")]),
        ("Advanced Data Linking", "ZA", &[("DataAutomaticallyLink", "C2"), ("DataGraphicsGallery", "D2")]),
    ]),
    ("Process", &[
        ("Subprocess", "ZS", &[("SubprocessCreateNew", "N"), ("SubprocessLinkToExisting", "L"), ("SubprocessCreateFromSelection", "S")]),
        ("Diagram Validation", "ZV", &[("DiagramCheckMenu", "D"), ("IgnoreThisIssueMenu", "I"), ("IssuesWindow", "W")]),
        ("SharePoint Workflow", "ZW", &[("SharePointWorkflowImport", "P"), ("SharePointWorkflowExport", "E"), ("CreateStageViewDiagram", "T"), ("CreateWorkflowDiagram", "O")]),
        ("Export", "ZE", &[("ExportToWord", "R")]),
    ]),
    ("Review", &[
        ("Proofing", "ZP", &[("Spelling", "S"), ("ResearchPane", "R"), ("Thesaurus", "E")]),
        ("Accessibility", "ZA", &[("AccessibilityChecker", "A")]),
        ("Language", "ZL", &[("Translate", "T"), ("LanguageCommands", "U")]),
        ("Comments", "ZC", &[("ReviewNewComment", "C"), ("CommentsPaneSplitButton", "P")]),
        ("Reports", "ZR", &[("ShapeReports", "O")]),
        ("Compare", "ZD", &[("CompareDrawings", "D")]),
    ]),
    ("View", &[
        ("Export", "ZE", &[("ExportPicture", "PI"), ("ExportToPowerPoint", "PP")]),
        ("Views", "ZV", &[("ViewFullScreenView", "S"), ("BrowserFullScreen", "U")]),
        ("Show", "ZS", &[("ShowRuler", "R"), ("ShowGrid", "G"), ("ShowPageBreaks", "B"), ("ShowGuides", "H"), ("TaskPanesMenu", "V"), ("RulerAndGridDialog", "L")]),
        ("Zoom", "ZZ", &[("ZoomDialog", "Q"), ("ZoomFitToWindow", "F"), ("ZoomPageWidth", "I")]),
        ("Visual Aids", "ZA", &[("DynamicGrid", "D"), ("AutoConnect", "C"), ("ConnectionPoints", "T"), ("SnapToggle", "M"), ("SnapToGrid", "X"), ("SnapAndGlueDialog", "K")]),
        ("Window", "ZW", &[("WindowNew", "N"), ("WindowsArrangeAll", "A"), ("WindowsCascade", "E"), ("WindowSwitchWindowsMenuWord", "W")]),
        ("Macros", "ZM", &[("MacroPlay", "PM"), ("AddOnsMenu", "O")]),
    ]),
    ("Developer", &[
        ("Code", "ZC", &[("VisualBasic", "V"), ("MacroPlayDeveloper", "PM"), ("MacroRecord", "R"), ("MacroRecorderPause", "S"), ("MacroSecurity", "AS"), ("RecorderStop", ""), ("RecorderResume", "")]),
        ("Add-ins", "ZA", &[("ComAddInsDialog", "J")]),
        ("Controls", "ZN", &[("ControlsGallery", ""), ("DesignMode", "DM"), ("ControlProperties", "L"), ("ViewVisualBasicCode", "C")]),
        ("Shape Design", "ZD", &[("ShowShapeSheet", "H"), ("DeveloperDrawingTools", "T"), ("OperationsMenu", "O"), ("ObjectsGroupMenu", "AG"), ("ShapeName", "N"), ("ShapeBehavior", "B"), ("ShapeProtection", "PR")]),
        ("Stencil", "ZS", &[("NewBlankStencilUS", "F"), ("NewBlankStencilMetric", "E")]),
        ("Show/Hide", "ZH", &[("DocumentStencil", "U"), ("DrawingExplorer", "W"), ("MasterExplorer", "M")]),
        ("Tools", "ZT", &[("EventMonitor", "K"), ("PersistentEvents", "Q"), ("PrintShapeSheet", "X")]),
    ]),
    ("Help", &[
        ("Help & Support", "Z", &[("Help", "H"), ("ContactUs", "C"), ("OfficeFeedbackHelpTab", "K"), ("ShowTraining", "S"), ("WhatsNewRecentUpdates", "W"), ("AboutDiaCraft", "A")]),
    ]),
    ("Container Format", &[
        ("Size", "ZS", &[("ContainerMargins", "M"), ("FitToContents", "F"), ("AutomaticResize", "A")]),
        ("Container Styles", "ZC", &[("ContainerStyles", "S"), ("ContainerHeadingStyles", "H")]),
        ("Membership", "ZM", &[("ContainerLock", "L"), ("SelectContents", "C"), ("ContainerDisband", "D")]),
    ]),
    ("ShapeSheet Design", &[
        ("View", "ZV", &[("ShapeSheetShowFormulas", "F"), ("ShapeSheetShowValues", "V"), ("ShapeSheetShowSections", "S"), ("StyleExplorer", "L")]),
        ("Sections", "ZS", &[("ShapeSheetInsertSection", "I"), ("ShapeSheetDeleteSection", "X")]),
        ("Rows", "ZR", &[("ShapeSheetInsertRow", "N"), ("ShapeSheetDeleteRow", "C")]),
        ("Editing", "ZC", &[("ShapeSheetEditFormula", "E"), ("ShapeData", "D"), ("SheetHyperlinkAdd", "H"), ("ShapeSheetShapeAction", "A")]),
        ("Formula Tracing", "ZF", &[("ShowFormulaTracingWindow", "W"), ("TracePrecedentCells", "P"), ("TraceDependentCells", "T"), ("TraceBack", "B"), ("TraceForward", "O")]),
    ]),
    ("Org Chart", &[
        ("Layout", "Z1", &[("OrgChartLayoutGallery", "V"), ("OrgChartRelayout", "R"), ("OrgChartFitToPage", "B"), ("OrgChartSynchronize", "Y"), ("OrgChartArrangeSubordinates", "LA")]),
        ("Arrange", "Z2", &[("OrgChartReportMoveFurther", "P"), ("OrgChartReportMoveCloser", "O"), ("Move", ""), ("OrgChartReportMoveLeft", "Q"), ("OrgChartReportMoveRight", "W"), ("OrgChartSubordinatesShowHide", "U")]),
        ("Shapes", "Z3", &[("OrgChartChangeStyle", "T"), ("OrgChartCardStyles", "C"), ("OrgChartShapeHeight", ""), ("OrgChartShapeWidth", ""), ("OrgChartPositionTypeChange", "N")]),
        ("Picture", "Z4", &[("OrgChartPictureInsert", "I"), ("OrgChartPictureChange", "A"), ("OrgChartPictureDelete", "D"), ("OrgChartPictureHide", "SX")]),
        ("Organization Data", "Z5", &[("OrgChartDataImport", "M"), ("OrgChartDataExport", "X"), ("OrgChartDataCompare", "E")]),
    ]),
    ("Cross-Functional Flowchart", &[
        ("Insert", "ZI", &[("InsertSwimlane", "Y1"), ("InsertSeparator", "H"), ("InsertPage", "P")]),
        ("Arrange", "ZA", &[("SwimlaneOrientation", "O"), ("SwimlaneDirection", "D"), ("ContainerMargins", "M"), ("SwimlaneEarlier", "E"), ("SwimlaneLater", "L")]),
        ("Design", "ZD", &[("RotateLaneLabel", "R"), ("SwimlaneStyles", "T")]),
    ]),
];

/// A menu, by the id of the control or row that opens it, with the keys of the rows that have one; every other row of it has none.
pub(super) type Menu = (&'static str, &'static [(&'static str, &'static str)]);

/// The keys of the rows of every menu that has one, DiaCraft's own rows' keys among them. A menu not listed has none (tiles, swatches, lists, the menus the
/// reference's were disabled in and the tabs that show only sometimes but Container Format).
#[rustfmt::skip]
pub(super) const MENUS: &[Menu] = &[
    ("PasteMenu", &[("Paste", "P"), ("PasteSpecialDialog", "S"), ("PasteAsHyperlink", "H"), ("PasteDuplicate", "L")]),
    ("ChangeCaseDialogClassic", &[("TextNormalCase", "N"), ("TextAllCaps", "A"), ("TextInitialCaps", "E"), ("TextSmallCaps", "S")]),
    ("DrawingToolsMenu", &[("RectangleTool", "R"), ("EllipseTool", "E"), ("LineTool", "L"), ("FreeformTool", "F"), ("ArcTool", "A"), ("PencilTool", "P")]),
    ("ShapeStylesGallery", &[("AllowThemes", "A"), ("RemoveTheme", "M")]),
    ("FillColorGallery", &[("FillDialog", "F"), ("FillGradientMenu", "G"), ("FillPatternMenu", "P"), ("FillTransparencyMenu", "T")]),
    ("FillGradientMenu", &[("FillGradientMore", "M")]),
    ("FillTransparencyMenu", &[("FillTransparencyMore", "M")]),
    ("LineColorGallery", &[("LineWeightGallery", "W"), ("LinePatternGallery", "D"), ("LineArrowsGallery", "A"), ("LineDialog", "L"), ("LineTransparencyMenu", "T"), ("DecorativeDashMenu", "E")]),
    ("LineTransparencyMenu", &[("LineTransparencyMore", "M")]),
    ("LineArrowsGallery", &[("ArrowsMore", "M"), ("BeginArrowMenu", "B"), ("EndArrowMenu", "E"), ("DecorativeBeginMenu", "DB"), ("DecorativeEndMenu", "DE")]),
    ("ShapeEffectsMenu", &[("ObjectEffectShadowGallery", "S"), ("ReflectionGallery", "R"), ("ObjectEffectGlowGallery", "G"), ("ObjectEffectSoftEdgesGallery", "E"), ("BevelShapeGallery", "B"), ("_3DRotationGallery", "D")]),
    ("ObjectEffectShadowGallery", &[("ShadowOptionsDialog", "S")]),
    ("ReflectionGallery", &[("ReflectionsMoreOptions", "R")]),
    ("ObjectEffectGlowGallery", &[("GlowsMoreOptions", "G")]),
    ("ObjectEffectSoftEdgesGallery", &[("SoftEdgesMoreOptions", "S")]),
    ("BevelShapeGallery", &[("_3DBevelOptionsDialog", "O")]),
    ("_3DRotationGallery", &[("_3DRotationOptionsDialog", "R")]),
    ("AlignGallery", &[("AlignShapesLeft", "L"), ("AlignShapesCenter", "C"), ("AlignShapesRight", "R"), ("AlignShapesTop", "T"), ("AlignShapesMiddle", "M"), ("AlignShapesBottom", "B")]),
    ("PositionMenu", &[("AvoidPageBreaks", "A"), ("ShapesMoveOffPageBreaks", "P"), ("SpacingOptionsDialog", "O"), ("ShapesRotateGallery", "T"), ("RotateDiagram", "D")]),
    ("ShapesRotateGallery", &[("ShapesRotateRight", "R"), ("ShapesRotateLeft", "L"), ("ShapesFlipVertical", "V"), ("ShapesFlipHorizontal", "H"), ("ShapesReverseEnds", "E")]),
    ("RotateDiagram", &[("DiagramRotateRight", "R"), ("DiagramRotateLeft", "L"), ("DiagramFlipVertical", "V"), ("DiagramFlipHorizontal", "H")]),
    ("ObjectsGroupMenu", &[("ObjectsGroup", "G"), ("ObjectsUngroup", "U"), ("ObjectsAddToGroup", "A"), ("ObjectsRemoveFromGroup", "R"), ("ObjectsConvertToGroup", "C")]),
    ("FindMenu", &[("FindDialog", "F"), ("ReplaceDialog", "R")]),
    ("LayersMenu", &[("LayerDialog", "A"), ("LayerPropertiesDialog", "L")]),
    ("SelectMenu", &[("SelectAll", "A"), ("SelectByTypeDialog", "T"), ("AreaSelect", "S"), ("LassoSelect", "L")]),
    ("BlankPageInsertMenu", &[("BackgroundPageInsert", "B"), ("DuplicateThisPage", "D")]),
    ("FlyoutAnchorInsertPictures", &[("PictureInsertFromFile", "P"), ("InsertM365Picture", "S"), ("ClipArtInsertDialog", "O")]),
    ("TextBoxInsertMenu", &[("TextBoxInsertVertical", "V")]),
    ("PensGallery", &[("PenAddFavorite", "A")]),
    ("LineThickness", &[("PenPressure", "P")]),
    ("PageSize", &[("PageFitToDrawing", "F"), ("MorePageSizes", "M")]),
    ("ThemesGallery", &[("ThemeApplyToNewShapes", "A")]),
    ("BackgroundsGallery", &[("BackgroundColor", "B")]),
    ("PageRelayoutGallery", &[("LayoutMoreOptions", "M")]),
    ("ConnectorsGallery", &[("ConnectorRightAngle", "R"), ("ConnectorStraightLines", "S"), ("ConnectorCurvedLines", "C"), ("ConnectorShowLineJumps", "J")]),
    ("RefreshMenu", &[("DataRefreshDialog", "D"), ("DataAutolinkAfterRefresh", "L")]),
    ("DataGraphicsGallery", &[("DataGraphicCreateNew", "C"), ("DataGraphicEdit", "E"), ("DataGraphicApplyAfterLinkingData", "A")]),
    ("LegendInsertGallery", &[("LegendInsertHorizontal", "H"), ("LegendInsertVertical", "V")]),
    ("SubprocessLinkToExisting", &[("SubprocessBrowseToOtherDocument", "B"), ("SubprocessEditLink", "L")]),
    ("DiagramCheckMenu", &[("RulesToCheck", "R"), ("RulesImportFrom", "M")]),
    ("LanguageCommands", &[("SetLanguage", "L"), ("LanguagePreferences", "P")]),
    ("CommentsPaneSplitButton", &[("ShowTags", "G")]),
    ("TaskPanesMenu", &[("ShapesWindow", "S"), ("ShapeDataWindowShowHide", "H"), ("PanAndZoomWindow", "P"), ("SizeAndPositionWindow", "O"), ("DiagramNavigationPane", "N")]),
    ("AutomaticResize", &[("AutomaticResizeNone", "N"), ("AutomaticResizeExpandAsNeeded", "E"), ("AutomaticResizeAlwaysFitToContents", "A")]),
    ("ContainerHeadingStyles", &[("ContainerHeadingTop", "T"), ("ContainerHeadingRight", "R"), ("ContainerHeadingBottom", "B"), ("ContainerHeadingLeft", "L"), ("ContainerRotateHeading", "H")]),
];

/// The keys of the palettes' rows, by the menu that opens with the palette: Use Default, No Fill or No Line, More Colors.... The swatches take none.
pub(super) const PALETTES: &[(&str, &[&str])] =
    &[("FontColorGallery", &["U", "M"]), ("FillColorGallery", &["U", "N", "M"]), ("LineColorGallery", &["U", "N", "M"])];

/// The reference's keys of a menu that DiaCraft has no row for, so that no key of its own takes them.
pub(super) const RESERVED_MENUS: &[(&str, &[&str])] = &[
    ("AlignGallery", &["A"]),
    ("PositionMenu", &["H", "V", "M"]),
    ("LineWeightGallery", &["L"]),
    ("LinePatternGallery", &["L"]),
    ("AddOnsMenu", &["B", "M", "R", "T", "V"]),
];
