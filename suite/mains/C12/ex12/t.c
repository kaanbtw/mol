#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_remove_if(t_list **begin, void *data_ref, int (*cmp)(), void (*free_fct)(void *));
static int hits;
static void freef(void *p){ free(p); hits++; }
static char *sdup(const char *s){ int n=0,i=0; char *d; while(s[n])n++; d=malloc((unsigned)n+1); while(i<=n){d[i]=s[i];i++;} return d; }
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *h = mk(sdup("a"), mk(sdup("b"), mk(sdup("a"), 0)));
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %s\n", hits, (char *)h->data);
    free(h->data); free(h);
    return 0;
}
