import { DialogButton, Focusable, TextField } from "@decky/ui";
import { useEffect, useState, VFC } from "react";
import { connectionError, logInWithShortToken, logOut, pendingLogin } from "../../api";
import { StatusMessage } from "../../components/StatusMessage";
import { useCssLoaderState } from "../../state";
import { FaArrowRightToBracket } from "react-icons/fa6";

export const LogInPage: VFC = () => {
  const { apiShortToken, apiFullToken, apiMeData } = useCssLoaderState();
  const [shortTokenInterimValue, setShortTokenIntValue] = useState<string>(apiShortToken);
  // The store may have started a login with the saved key before this tab opened.
  const [request, setRequest] = useState(pendingLogin);
  useEffect(() => {
    if (!request) return;
    let active = true;
    request.then(() => {
      if (active) setRequest(undefined);
    });
    return () => {
      active = false;
    };
  }, [request]);

  return (
    // The outermost div is to push the content down into the visible area
    <div>
      <div>
        {apiFullToken ? (
          <h1 style={{ fontWeight: "bold", fontSize: "2em" }}>Your Account</h1>
        ) : (
          <h1 style={{ fontSize: "1em", fontWeight: "normal" }}>
            <span style={{ fontWeight: "bold", fontSize: "2em" }}>Log In</span>
          </h1>
        )}
        {apiFullToken ? (
          <>
            <Focusable style={{ display: "flex", alignItems: "center" }}>
              <div style={{ minWidth: "65%", marginRight: "auto" }}>
                {apiMeData ? (
                  <>
                    <span>Logged In As {apiMeData.username}</span>
                  </>
                ) : (
                  <StatusMessage
                    status={request ? "loading" : "error"}
                    message={request ? undefined : connectionError}
                    onRetry={() => setRequest(logInWithShortToken())}
                  />
                )}
              </div>
              <DialogButton
                style={{
                  maxWidth: "30%",
                  height: "50%",
                  marginLeft: "auto",
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "center",
                  gap: "0.5em",
                }}
                onClick={() => {
                  setRequest(undefined);
                  logOut();
                }}
              >
                <span>Unlink My Deck</span>
              </DialogButton>
            </Focusable>
          </>
        ) : request ? (
          <StatusMessage status="loading" />
        ) : (
          <>
            <Focusable style={{ display: "flex", alignItems: "center", width: "100%" }}>
              <div style={{ minWidth: "65%", marginRight: "auto" }}>
                <TextField
                  disabled={!!apiFullToken}
                  label="DeckThemes Account Key"
                  bIsPassword
                  value={shortTokenInterimValue}
                  onChange={(e) => setShortTokenIntValue(e.target.value)}
                />
              </div>
              <DialogButton
                disabled={shortTokenInterimValue.length !== 12}
                onClick={() => setRequest(logInWithShortToken(shortTokenInterimValue))}
                style={{
                  maxWidth: "30%",
                  height: "50%",
                  marginLeft: "auto",
                  display: "flex",
                  alignItems: "center",
                  justifyContent: "center",
                  gap: "0.5em",
                }}
              >
                <FaArrowRightToBracket style={{ height: "1.5em", width: "1.5em" }} />
                <span>Log In</span>
              </DialogButton>
            </Focusable>
          </>
        )}
        <p>
          Logging in gives you access to star themes, saving them to their own page where you can
          quickly find them.
          <br />
          Create an account on deckthemes.com and generate an account key on your profile page.
          <br />
        </p>
      </div>
    </div>
  );
};
