#include <stdio.h>
#include <stdlib.h>
char **ft_split(char *str, char *charset);
static void show(char *s, char *cs){
    char **p = ft_split(s, cs);
    int i = 0;
    while (p[i]) {
        if (i) printf("|");
        printf("%s", p[i]);
        free(p[i]);
        i++;
    }
    printf("#%d\n", i);
    free(p);
}
int main(void){
    show("a,b,,c", ",");
    show("", ",");
    show("abc", "");
    show(",,a,", ",");
    show("  x  y ", " ");
    return 0;
}
