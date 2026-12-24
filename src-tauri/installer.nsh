; Additions to Tauri's installer, which includes this file ahead of its own code.
;
; It looks for an installed Soulgem, or for Tunebox as it was called before, says
; what it found on the first page and then updates it without further questions.
; Tauri's own page would suggest to uninstall the old version first. Whatever is
; done here must leave the library alone. It is in %APPDATA%\${BUNDLEID}, which
; both names share.
!include "${__FILEDIR__}\associations.nsh"

!define /ifndef OLDNAME "Tunebox"
!define /ifndef OLDBINARY "tunebox"

Var Quick       ; 1 if the first page is all that needs an answer
Var OldDir      ; Where the program with the old name is, empty if there is none
Var Updating    ; 1 if that is because this Soulgem is installed already
Var Told        ; 1 if the first page said that the program with the old name goes
Var OldDesktop  ; 1 if that one had a shortcut on the desktop
Var NextText
Var WelcomeTitle
Var WelcomeText
Var FinishTitle
Var FinishText

!define MUI_CUSTOMFUNCTION_GUIINIT FindExisting
!define MUI_WELCOMEPAGE_TITLE "$WelcomeTitle"
!define MUI_WELCOMEPAGE_TEXT "$WelcomeText"
!define MUI_PAGE_CUSTOMFUNCTION_SHOW WelcomeShow
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE WelcomeLeave

; Tauri inserts this once all of its variables exist, so functions can use them.
!macro NSIS_HOOK_PREFINISHPAGE
  !define MUI_FINISHPAGE_TITLE "$FinishTitle"
  !define MUI_FINISHPAGE_TEXT "$FinishText"
  !define MUI_PAGE_CUSTOMFUNCTION_SHOW FinishShow
  ; The last page declares this a little too late for the function below.
  !ifndef MUI_FINISHPAGE_SHOWREADME_VARIABLES
    !define MUI_FINISHPAGE_SHOWREADME_VARIABLES
    Var mui.FinishPage.ShowReadme
  !endif

  Function FindOldName
    StrCpy $OldDir ""
    ; Other programs could have the same name, so compare the publisher as well.
    ReadRegStr $0 SHCTX "${WINDOWSUNINSTKEY}\${OLDNAME}" "Publisher"
    ${If} $0 == "${MANUFACTURER}"
      ReadRegStr $0 SHCTX "${WINDOWSUNINSTKEY}\${OLDNAME}" "UninstallString"
      StrCpy $0 $0 -1 1 ; Without the quotes
      ${If} ${FileExists} "$0"
        ${GetParent} $0 $OldDir
        ; Both in one folder share the uninstaller, which is the newer one's then.
        ${IfThen} ${FileExists} "$OldDir\${MAINBINARYNAME}.exe" ${|} StrCpy $OldDir "" ${|}
      ${EndIf}
    ${EndIf}
  FunctionEnd

  Function FindExisting
    StrCpy $WelcomeTitle "$(MUI_TEXT_WELCOME_INFO_TITLE)"
    StrCpy $WelcomeText "$(MUI_TEXT_WELCOME_INFO_TEXT)"
    StrCpy $FinishTitle "$(MUI_TEXT_FINISH_INFO_TITLE)"
    StrCpy $FinishText "$(MUI_TEXT_FINISH_INFO_TEXT)"
    ; Command line options decide for themselves.
    ${If} $PassiveMode = 1
    ${OrIf} $UpdateMode = 1
    ${OrIf} $CmdLineInstallDir != ""
      Return
    ${EndIf}

    Call FindOldName
    ReadRegStr $ExistingVersion SHCTX "${UNINSTKEY}" "DisplayVersion"
    Call GetPreviousInstallLocation
    ${If} $ExistingVersion != ""
    ${AndIf} ${FileExists} "$PreviousInstallDir\${MAINBINARYNAME}.exe"
      nsis_tauri_utils::SemverCompare "${VERSION}" $ExistingVersion
      Pop $VersionCompareResult
      ; An older version might not be able to open the library. Tauri's page warns.
      ${IfThen} $VersionCompareResult = -1 ${|} Return ${|}
      StrCpy $Quick 1
      StrCpy $Updating 1
      ${If} $VersionCompareResult = 0
        StrCpy $NextText "&Reinstall"
        StrCpy $WelcomeTitle "Reinstall ${PRODUCTNAME}"
        StrCpy $WelcomeText "${PRODUCTNAME} ${VERSION} is already installed on this computer. This installs it again over that copy."
        StrCpy $FinishText "${PRODUCTNAME} ${VERSION} has been installed again."
      ${Else}
        StrCpy $NextText "&Update"
        StrCpy $WelcomeTitle "Update ${PRODUCTNAME}"
        StrCpy $WelcomeText "${PRODUCTNAME} $ExistingVersion is installed on this computer. This updates it to ${VERSION}."
        StrCpy $FinishText "${PRODUCTNAME} has been updated from $ExistingVersion to ${VERSION}."
      ${EndIf}
      ${If} $OldDir != ""
        StrCpy $Told 1
        StrCpy $WelcomeText "$WelcomeText ${OLDNAME}, as it was called before, is still installed as well and will be removed."
      ${EndIf}
      StrCpy $FinishTitle "${PRODUCTNAME} is ready"
      StrCpy $WelcomeText "$WelcomeText$\r$\n$\r$\nYour library, playlists and settings stay as they are.$\r$\n$\r$\nIf ${PRODUCTNAME} is running, it will be closed."
    ${ElseIf} $OldDir != ""
      StrCpy $Told 1
      StrCpy $WelcomeTitle "Update ${OLDNAME} to ${PRODUCTNAME}"
      StrCpy $WelcomeText "${OLDNAME} is installed on this computer. It is called ${PRODUCTNAME} now. This installs ${PRODUCTNAME} ${VERSION} and removes ${OLDNAME}.$\r$\n$\r$\nYour library, playlists and settings stay as they are.$\r$\n$\r$\nIf ${OLDNAME} is running, it will be closed."
      StrCpy $FinishTitle "${PRODUCTNAME} is ready"
      StrCpy $FinishText "${OLDNAME} has been updated to ${PRODUCTNAME} ${VERSION}."
      ; Next to where it was, unless something else has that folder or an entry of
      ; a deleted ${PRODUCTNAME} is left, which Tauri's page has to deal with.
      ${GetParent} $OldDir $0
      ${IfNot} ${FileExists} "$0\${PRODUCTNAME}\*.*"
      ${AndIf} $ExistingVersion == ""
        StrCpy $INSTDIR "$0\${PRODUCTNAME}"
        StrCpy $NextText "&Update"
        StrCpy $Quick 1
      ${EndIf}
    ${EndIf}
  FunctionEnd

  Function WelcomeShow
    ${If} $NextText != ""
      GetDlgItem $0 $HWNDPARENT 1
      SendMessage $0 ${WM_SETTEXT} 0 "STR:$NextText"
    ${EndIf}
  FunctionEnd

  ; Passive mode skips the pages in between and closes a running Soulgem without
  ; asking again. Update mode keeps the shortcuts as they are.
  Function WelcomeLeave
    ${If} $Quick = 1
      StrCpy $PassiveMode 1
      ${IfThen} $Updating = 1 ${|} StrCpy $UpdateMode 1 ${|}
    ${EndIf}
  FunctionEnd

  Function FinishShow
    ${If} $Quick = 1 ; An update is no reason to offer a desktop shortcut.
      SendMessage $mui.FinishPage.ShowReadme ${BM_SETCHECK} ${BST_UNCHECKED} 0
      ShowWindow $mui.FinishPage.ShowReadme ${SW_HIDE}
    ${EndIf}
  FunctionEnd

  ; Its own uninstaller knows best what belongs to it. Run silently, it closes the
  ; program and keeps the application data.
  Function RemoveOldName
    ${IfNot} ${Silent}
    ${AndIf} $PassiveMode <> 1
    ${AndIf} $Told <> 1
      Return
    ${EndIf}
    Call FindOldName
    ${IfThen} $OldDir == "" ${|} Return ${|}
    ${IfThen} ${FileExists} "$DESKTOP\${OLDNAME}.lnk" ${|} StrCpy $OldDesktop 1 ${|}
    DetailPrint "Removing ${OLDNAME}. The library stays."
    ExecWait '"$OldDir\uninstall.exe" /S _?=$OldDir' $0
    ${If} ${FileExists} "$OldDir\${OLDBINARY}.exe"
      DetailPrint "${OLDNAME} couldn't be removed. You can do that in Windows Settings."
      StrCpy $OldDesktop 0
    ${Else}
      ; An uninstaller that is told to run in place can't delete itself.
      Delete "$OldDir\uninstall.exe"
      RMDir "$OldDir"
    ${EndIf}
    SetOutPath $INSTDIR
  FunctionEnd
!macroend

!macro NSIS_HOOK_PREINSTALL
  Call RemoveOldName
  ; Nothing to update in place here, and passive mode would add a desktop shortcut.
  ${If} $Quick = 1
  ${AndIf} $UpdateMode <> 1
    StrCpy $PassiveMode 0
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !insertmacro RegisterAudio
  ${If} $Quick = 1
    ; Back to normal for the last page, and go there right away.
    StrCpy $PassiveMode 0
    SetAutoClose true
  ${EndIf}
  ${If} $OldDesktop = 1
    StrCpy $UpdateMode 0
    Call CreateOrUpdateDesktopShortcut
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  !insertmacro UnregisterAudio
!macroend
