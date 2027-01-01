/* Lab-only C ABI for the Experiment-01 Today view model.
 *
 * The app and live C ABI was retired in round 5: both native shells now use the
 * generated UniFFI bindings in mobile/uniffi (`AppHandle` for the fixture app,
 * `LiveApp` for the live server). Nothing links this header into an app.
 * It remains only for the Today lab harness and its unit tests. */
#ifndef FACTKEEP_MOBILE_H
#define FACTKEEP_MOBILE_H

/* Returns a newly allocated JSON view model, or NULL on invalid input. */
char *fk_today_view(const char *input_json);

/* Frees a string returned by any fk_* function. */
void fk_string_free(char *value);

#endif