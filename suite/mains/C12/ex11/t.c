#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
t_list *ft_list_find(t_list *begin, void *data_ref, int (*cmp)());
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *h = mk("a", mk("b", 0));
    printf("%s\n%d\n", (char *)ft_list_find(h, "b", cmp)->data, ft_list_find(h, "z", cmp) == 0);
    free(h->next); free(h);
    return 0;
}
