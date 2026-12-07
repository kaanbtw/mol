#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
t_list *ft_list_at(t_list *begin, unsigned int nbr);
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk("a", mk("b", mk("c", 0)));
    printf("%s\n%d\n", (char *)ft_list_at(h, 1)->data, ft_list_at(h, 5) == 0);
    free(h->next->next); free(h->next); free(h);
    return 0;
}
