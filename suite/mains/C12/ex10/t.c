#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_foreach_if(t_list *begin, void (*f)(void *), void *data_ref, int (*cmp)());
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void show(void *p){ printf("%s ", (char *)p); }
int main(void){
    t_list *h = mk("a", mk("b", mk("a2", 0)));
    ft_list_foreach_if(h, show, "a", cmp);
    printf("\n");
    free(h->next->next); free(h->next); free(h);
    return 0;
}
